//! `reload` - the `reload` mutation's runner.

use crate::error::CliError;
use crate::out;
use theme_manager_client::ThemeManagerClient;

/// Reloads `config.toml` and `themes.toml` - providers and targets
/// re-resolve, themes re-register.
pub(crate) async fn run(client: &ThemeManagerClient, json: bool) -> Result<(), CliError> {
    let applied = client.reload().await?;
    if json {
        return out::json(&applied);
    }
    out::applied("reload", &applied);
    Ok(())
}
