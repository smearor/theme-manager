use crate::cli::Commands;
use clap::Parser;
use std::net::SocketAddr;
use std::path::PathBuf;
use theme_manager_model::BusName;

/// Command line arguments for `theme-managerd`.
#[derive(Debug, Parser)]
#[command(name = "theme-managerd", about = "Smearor theme manager daemon", version)]
pub struct Args {
    /// Path to `config.toml`. Defaults to the discovery order (§15):
    /// `./`, the XDG config dir, then the packaged `/usr/share`
    /// fallback; a fresh install seeds the XDG location.
    #[arg(long)]
    pub config: Option<PathBuf>,
    /// Overrides the `themes.toml` location (wins over the config's
    /// `themes_path` and the config-dir sibling).
    #[arg(long)]
    pub themes: Option<PathBuf>,
    /// GraphQL listen address. Declared now, bound from phase 3 on;
    /// bare `--graphql-listen` means the default `0.0.0.0:7280`.
    #[arg(long, num_args = 0..=1, default_missing_value = "0.0.0.0:7280")]
    pub graphql_listen: Option<SocketAddr>,
    /// Expose `io.smearor.ThemeManager1` on the session bus under
    /// NAME - bare `--dbus` uses the service's default `BUS_NAME`.
    /// A custom name lets a second daemon instance coexist with the
    /// first; the well-known name syntax is validated at parse.
    #[arg(long, value_name = "NAME", num_args = 0..=1, default_missing_value = theme_manager_dbus::BUS_NAME)]
    pub dbus: Option<BusName>,
    /// MCP listen address (streamable HTTP). Declared now, bound
    /// from phase 3 on; bare `--mcp-listen` binds `0.0.0.0:7290`.
    #[arg(long, num_args = 0..=1, default_missing_value = "0.0.0.0:7290")]
    pub mcp_listen: Option<SocketAddr>,
    /// Applies THEME once and exits - the phase-2 verification path:
    /// the rollout runs through the real providers and the
    /// `ApplyReport` is printed on stdout.
    #[arg(long, value_name = "THEME")]
    pub apply: Option<String>,
    /// Converts a launcher-era `themes.toml` (OLD path) into the new
    /// schema and writes it to the resolved themes location
    /// (`--themes` > `config.themes_path` > config-dir sibling), then
    /// exits - the §4.1 one-shot migration.
    #[arg(long, value_name = "OLD_TOML")]
    pub migrate_themes: Option<PathBuf>,
    /// Service management commands; the daemon starts when absent.
    #[command(subcommand)]
    pub command: Option<Commands>,
}
