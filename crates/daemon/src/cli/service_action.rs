use clap::Subcommand;
use miette::IntoDiagnostic;
use smearor_commons_daemon::ServiceUnit;
use tracing::info;

/// Lifecycle actions for the `theme-managerd` user service.
#[derive(Debug, Subcommand)]
pub enum ServiceAction {
    /// Write the unit file under `systemd/user/` and enable it.
    Install {
        /// Start the service right after enabling.
        #[arg(long)]
        now: bool,
    },
    /// Disable and remove the unit file.
    Uninstall,
}

impl ServiceAction {
    /// Installs or removes the systemd user unit without starting
    /// the daemon.
    ///
    /// The `ServiceUnit` defaults match this daemon's lifecycle:
    /// `Type=notify`/`NotifyAccess=main` (`sd_notify::ready` after
    /// the engine spawn, `STOPPING=1` via
    /// `wait_for_shutdown_and_stopping`) and `WatchdogSec=30s` (the
    /// `sd_notify::Watchdog` arm in `ThemeManagerRuntime::run` feeds
    /// it). Errors are fatal - the exit code reports them to the
    /// caller.
    pub fn run(&self) -> miette::Result<()> {
        let unit = ServiceUnit::new("theme-managerd", "smearor theme manager daemon");
        match self {
            ServiceAction::Install { now } => {
                let path = unit.install(*now).into_diagnostic()?;
                info!("installed {}", path.display());
            }
            ServiceAction::Uninstall => {
                unit.uninstall().into_diagnostic()?;
                info!("uninstalled {}", unit.service_name());
            }
        }
        Ok(())
    }
}
