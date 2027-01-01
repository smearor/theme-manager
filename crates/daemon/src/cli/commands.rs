use crate::cli::ServiceAction;
use clap::Subcommand;

/// Top-level subcommands of `theme-managerd`.
#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Manage the systemd user service.
    Service {
        /// The service action to perform.
        #[command(subcommand)]
        action: ServiceAction,
    },
}
