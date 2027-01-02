//! `set` - the `setTheme` mutation's runner.

use crate::error::CliError;
use crate::out;
use theme_manager_client::ThemeManagerClient;
use theme_manager_model::ThemeName;

/// Applies `name` - resolves once `ThemeApplied` reports the rollout
/// and prints the per-provider results.
pub(crate) async fn run(client: &ThemeManagerClient, name: &ThemeName, json: bool) -> Result<(), CliError> {
    let applied = client.set_theme(name.clone()).await?;
    if json {
        return out::json(&applied);
    }
    out::applied("set", &applied);
    Ok(())
}
