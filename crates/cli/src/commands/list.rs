//! `list` - the `themes` query's runner.

use crate::error::CliError;
use crate::out;
use theme_manager_client::ThemeManagerClient;

/// Lists every configured theme - name, preferred mode, providers,
/// follow opt-in, description.
pub(crate) async fn run(client: &ThemeManagerClient, json: bool) -> Result<(), CliError> {
    let themes = client.themes().await?;
    if json {
        return out::json(&themes);
    }
    out::themes(&themes);
    Ok(())
}
