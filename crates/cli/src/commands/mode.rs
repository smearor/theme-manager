//! `mode` - the `setTargetMode` mutation's runner.

use crate::error::CliError;
use crate::out;
use theme_manager_client::ThemeManagerClient;
use theme_manager_model::Label;
use theme_manager_model::StyleMode;

/// Sets `label`'s participation `mode` - `none`, `fixed`, `remember`
/// or `follow`.
pub(crate) async fn run(client: &ThemeManagerClient, label: &Label, mode: StyleMode, json: bool) -> Result<(), CliError> {
    let applied = client.set_target_mode(label.clone(), mode).await?;
    if json {
        return out::json(&applied);
    }
    out::applied("mode", &applied);
    Ok(())
}
