//! `theme-managerd`: the theme manager daemon.
//!
//! Discovers (or seeds) the TOML configuration, loads and validates
//! it into an `Engine` and runs it behind a `ThemeManagerRuntime` on
//! a single-threaded Tokio runtime. The daemon is headless by
//! design - interfaces (GraphQL, D-Bus, MCP) are declared as flags
//! and land in phase 3.

mod cli;
mod default_config;
mod default_themes;

use crate::cli::Args;
use crate::cli::Commands;
use clap::Parser;
use miette::IntoDiagnostic;
use miette::miette;
use smearor_commons_daemon::AuthToken;
use smearor_commons_daemon::init_tracing;
use smearor_commons_daemon::sd_notify;
use smearor_commons_daemon::spawn_interface;
use smearor_commons_daemon::wait_for_shutdown_and_stopping;
use smearor_commons_xdg::AppDirs;
use std::path::Path;
use std::path::PathBuf;
use theme_manager_dbus::DbusInterface;
use theme_manager_engine::APP_NAME;
use theme_manager_engine::CONFIG_FILE_NAME;
use theme_manager_engine::Config;
use theme_manager_engine::Engine;
use theme_manager_engine::Load;
use theme_manager_engine::migrate_themes;
use theme_manager_graphql::GraphqlInterface;
use theme_manager_graphql::InterfaceAuth;
use theme_manager_mcp::McpInterface;
use theme_manager_mcp::ThemeResources;
use theme_manager_model::ThemeName;
use theme_manager_providers::ProviderRegistry;
use theme_manager_runtime::ThemeManagerRuntime;
use tokio::runtime::Builder;
use tokio::runtime::Runtime;
use tracing::info;
use tracing::warn;

fn main() -> miette::Result<()> {
    // Best-effort: an already-installed subscriber is not fatal.
    if let Err(error) = init_tracing(None) {
        eprintln!("tracing init failed: {error}");
    }
    let args = Args::parse();
    // Service management never starts the daemon.
    if let Some(Commands::Service { action }) = args.command {
        return action.run();
    }
    // Config discovery (§15): `--config` wins, else the search order
    // (./ -> XDG -> /usr/share); nothing found falls back to the XDG
    // default as the seed target.
    let config_path = args.config.clone().or_else(discover_config_path).unwrap_or_else(Config::default_path);
    if !config_path.exists() {
        // Fresh install (packaged unit, new user): seed a working
        // default pair instead of dying on the I/O error.
        default_config::seed(&config_path).into_diagnostic()?;
        info!(path = %config_path.display(), "no configuration found - seeded defaults");
    }
    // `--migrate-themes OLD.toml`: one-shot conversion to the new
    // themes schema - writes next to the resolved themes path and
    // exits (§4.1). Runs before the engine so a bad old file never
    // blocks the daemon itself.
    if let Some(old_path) = &args.migrate_themes {
        return run_migrate_themes(&config_path, &args, old_path);
    }
    info!(path = %config_path.display(), "loading theme-manager configuration");
    let engine = Engine::load(&config_path, args.themes.clone(), None).map_err(|e| miette!("failed to load {}: {e}", config_path.display()))?;
    // `--apply THEME`: one-shot mode - roll out through the
    // production providers, print the report, exit (§2.4).
    if let Some(theme) = &args.apply {
        return run_one_shot(engine, theme);
    }
    let default_theme = engine.default_theme().cloned();
    // The `theme://` resources read these files - captured before
    // the engine moves into the runtime.
    let (config_source, themes_source) = engine.source_paths();
    let theme_resources = ThemeResources {
        config: config_source.map(Path::to_path_buf),
        themes: themes_source.map(Path::to_path_buf),
    };
    // The auth token only exists when an HTTP interface is bound -
    // the GraphQL endpoint and MCP over HTTP share it.
    let interface_auth = if args.graphql_listen.is_some() || args.mcp_listen.is_some() {
        Some(generate_interface_auth()?)
    } else {
        None
    };
    let runtime_tokio = build_tokio_runtime()?;
    runtime_tokio.block_on(async {
        let (runtime, handle) = ThemeManagerRuntime::with_providers(engine, ProviderRegistry::production());
        let mut task = runtime.spawn();
        // Like the runtime below: a failed serve (e.g. address in use)
        // is logged, not propagated - the daemon keeps its engine.
        if let (Some(addr), Some(auth)) = (args.graphql_listen, interface_auth.clone()) {
            spawn_interface(GraphqlInterface::new(handle.clone(), addr, auth));
        }
        if let (Some(addr), Some(auth)) = (args.mcp_listen, interface_auth) {
            spawn_interface(McpInterface::new(handle.clone(), addr, auth, theme_resources));
        }
        // `io.smearor.ThemeManager1` on the session bus - a missing
        // bus or a taken name logs, the daemon keeps its engine.
        if let Some(bus_name) = &args.dbus {
            spawn_interface(DbusInterface::new(handle.clone(), bus_name.clone()));
        }
        // The configured default theme is applied before READY=1, so
        // `systemctl start` returns with the theme rolled out. A
        // rejection is a warning, not fatal - the daemon still
        // serves interfaces.
        if let Some(name) = default_theme {
            match handle.apply_theme(name.clone()).await {
                Ok(_) => info!(theme = %name, "applied default theme"),
                Err(error) => warn!(theme = %name, %error, "failed to apply default theme"),
            }
        }
        // Engine running - under Type=notify units this releases
        // `systemctl start`; the datagram is a no-op otherwise.
        if let Err(error) = sd_notify::ready() {
            warn!(%error, "sd_notify READY=1 failed");
        }
        tokio::select! {
            result = &mut task => match result {
                Ok(()) => info!("engine runtime stopped"),
                Err(error) => warn!(%error, "engine runtime task failed"),
            },
            () = shutdown_signal() => {
                // Dropping the handle closes the command channel; the
                // run loop ends on its next iteration.
                drop(handle);
                match task.await {
                    Ok(()) => info!("engine runtime stopped"),
                    Err(error) => warn!(%error, "engine runtime task failed"),
                }
            }
        }
        Ok(())
    })
}

/// Issues the ephemeral interface token - written to
/// `$XDG_RUNTIME_DIR/theme-manager/auth.token` (mode 0600) by
/// [`AuthToken::issue`] - as the credential GraphQL and MCP-over-HTTP
/// clients present as `Authorization: Bearer` / `connection_init`
/// `authToken`.
fn generate_interface_auth() -> miette::Result<InterfaceAuth> {
    Ok(InterfaceAuth::bearer(AuthToken::issue(&AppDirs::new(APP_NAME)).into_diagnostic()?))
}

/// `--apply THEME` (§2.3): rolls the theme out through the
/// production provider registry, prints the `ApplyReport` on stdout
/// and exits - the interface stand-in until Phase 3.
fn run_one_shot(engine: Engine, theme: &str) -> miette::Result<()> {
    let name = ThemeName::new(theme).map_err(|error| miette!("invalid theme name '{theme}': {error}"))?;
    let runtime_tokio = build_tokio_runtime()?;
    runtime_tokio.block_on(async move {
        let (runtime, handle) = ThemeManagerRuntime::with_providers(engine, ProviderRegistry::production());
        let task = runtime.spawn();
        let result = handle.apply_theme(name.clone()).await;
        drop(handle);
        if let Err(error) = task.await {
            warn!(%error, "engine runtime task failed");
        }
        let confirmed = result.map_err(|error| miette!("apply '{name}' failed: {error}"))?;
        match confirmed.snapshot.last_apply {
            Some(report) => println!("{}", serde_json::to_string_pretty(&report).into_diagnostic()?),
            None => warn!("apply confirmed without a report"),
        }
        Ok(())
    })
}

/// The config path found by the §15 discovery order (`./`, the XDG
/// config dir, `/usr/share`).
fn discover_config_path() -> Option<PathBuf> {
    Config::discover_config_dir(&Config::config_dirs()).map(|dir| dir.join(CONFIG_FILE_NAME))
}

/// A single-threaded Tokio runtime for the engine loop.
fn build_tokio_runtime() -> miette::Result<Runtime> {
    Builder::new_current_thread().enable_all().build().into_diagnostic()
}

/// The daemon's graceful-stop future: on SIGTERM/SIGINT send
/// `STOPPING=1` (systemd's `TimeoutStopSec` accounting starts), then
/// the engine loop ends. A failed wait falls back to running on.
async fn shutdown_signal() {
    if let Err(error) = wait_for_shutdown_and_stopping().await {
        warn!(%error, "shutdown signal wait failed - running on");
        std::future::pending::<()>().await;
    }
    info!("shutdown signal received");
}

/// `--migrate-themes OLD.toml` (§4.1): converts the launcher-era
/// themes file to the new schema at the resolved themes location and
/// exits. The output path follows the normal precedence -
/// `--themes` > `config.themes_path` > config-dir sibling.
fn run_migrate_themes(config_path: &Path, args: &Args, old_path: &Path) -> miette::Result<()> {
    let config = Config::load(config_path).map_err(|e| miette!("failed to load {}: {e}", config_path.display()))?;
    let out_path = config.resolved_themes_path(args.themes.as_deref(), config_path);
    info!(old = %old_path.display(), out = %out_path.display(), "migrating themes.toml");
    let report = migrate_themes(old_path, &out_path).map_err(|e| miette!("migration failed: {e}"))?;
    println!("migrated {} themes -> {}", report.themes, report.out_path.display());
    for path in &report.css_files {
        println!("  css: {}", path.display());
    }
    for warning in &report.warnings {
        warn!("{warning}");
    }
    Ok(())
}
