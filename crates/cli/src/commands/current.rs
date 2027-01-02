//! `current` - the `current` + `snapshot` queries' runner.

use crate::error::CliError;
use crate::out;
use theme_manager_client::ThemeManagerClient;

/// Prints the currently applied theme plus the effective mode the
/// engine resolved for it.
pub(crate) async fn run(client: &ThemeManagerClient, json: bool) -> Result<(), CliError> {
    let current = client.current().await?;
    let effective_mode = client.snapshot().await?.effective_mode;
    if json {
        return out::json(&(current.as_ref().map(|theme| &theme.name), effective_mode));
    }
    out::current(current.as_ref(), effective_mode);
    Ok(())
}
