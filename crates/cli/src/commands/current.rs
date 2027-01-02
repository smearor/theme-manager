//! `current` - the `current` + `snapshot` queries' runner.

use crate::error::CliError;
use crate::out;
use theme_manager_client::ThemeManagerClient;

/// Prints the currently applied theme plus the effective mode the
/// engine resolved for it; `--verbose` prints the complete snapshot
/// projection instead (the §3.6 snapshot row).
pub(crate) async fn run(client: &ThemeManagerClient, verbose: bool, json: bool) -> Result<(), CliError> {
    let snapshot = client.snapshot().await?;
    if json {
        let current = client.current_theme().await?;
        if verbose {
            return out::json(&snapshot);
        }
        return out::json(&(current.as_ref().map(|theme| &theme.name), snapshot.effective_mode));
    }
    if verbose {
        out::snapshot(&snapshot);
    } else {
        let current = client.current_theme().await?;
        out::current(current.as_ref(), snapshot.effective_mode);
    }
    Ok(())
}
