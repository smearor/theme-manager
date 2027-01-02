//! `clear-overrides` - the `clearTargetOverrides` mutation's runner.

use crate::error::CliError;
use crate::out;
use theme_manager_client::ThemeManagerClient;
use theme_manager_model::Label;

/// Clears `label`'s permanently remembered named-color overrides.
pub(crate) async fn run(client: &ThemeManagerClient, label: &Label, json: bool) -> Result<(), CliError> {
    let applied = client.clear_target_overrides(label.clone()).await?;
    if json {
        return out::json(&applied);
    }
    out::applied("clear-overrides", &applied);
    Ok(())
}
