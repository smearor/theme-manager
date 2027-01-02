//! `snapshot` - the `snapshot` query's runner.

use crate::error::CliError;
use crate::out;
use theme_manager_client::ThemeManagerClient;

/// Prints the complete state projection - themes, effective mode,
/// follow switch, target participation, last rollout.
pub(crate) async fn run(client: &ThemeManagerClient, json: bool) -> Result<(), CliError> {
    let snapshot = client.snapshot().await?;
    if json {
        return out::json(&snapshot);
    }
    out::snapshot(&snapshot);
    Ok(())
}
