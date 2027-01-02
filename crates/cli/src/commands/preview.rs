//! `preview` - the `previewTheme` mutation's runner.

use crate::error::CliError;
use crate::out;
use theme_manager_client::ThemeManagerClient;
use theme_manager_model::ThemeName;

/// Computes `name`'s `ApplyPlan` without applying it and prints the
/// planned provider steps.
pub(crate) async fn run(client: &ThemeManagerClient, name: &ThemeName, json: bool) -> Result<(), CliError> {
    let plan = client.preview_theme(name.clone()).await?;
    if json {
        return out::json(&plan);
    }
    out::plan(&plan);
    Ok(())
}
