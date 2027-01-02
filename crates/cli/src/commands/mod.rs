//! Per-command runners - one file per `theme-ctl` subcommand, each
//! mapping to one field of the daemon's GraphQL schema.

mod clear_overrides;
mod current;
mod follow;
mod list;
mod mode;
mod preview;
mod reload;
mod set;
mod snapshot;
mod watch;
mod watch_state;

use crate::args::Commands;
use crate::error::CliError;
use theme_manager_client::ThemeManagerClient;

/// Dispatches the parsed command against `client`; `json` switches
/// the printers to JSON output.
pub(crate) async fn run(client: &ThemeManagerClient, command: &Commands, json: bool) -> Result<(), CliError> {
    match command {
        Commands::List { verbose } => list::run(client, *verbose, json).await,
        Commands::Current { verbose } => current::run(client, *verbose, json).await,
        Commands::Snapshot => snapshot::run(client, json).await,
        Commands::Set { name } => set::run(client, name, json).await,
        Commands::Preview { name } => preview::run(client, name, json).await,
        Commands::Mode { label, mode } => mode::run(client, label, *mode, json).await,
        Commands::Follow { enabled } => follow::run(client, *enabled, json).await,
        Commands::Clear { label } => clear_overrides::run(client, label, json).await,
        Commands::Reload => reload::run(client, json).await,
        Commands::Watch => watch::run(client, json).await,
        Commands::WatchState => watch_state::run(client, json).await,
        // `main` intercepts this local command before the runtime
        // starts - reaching it here is a no-op.
        Commands::ShellCompletions(_) => Ok(()),
    }
}
