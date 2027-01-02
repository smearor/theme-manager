//! `follow` - the `setFollowEnabled` mutation's runner.

use crate::error::CliError;
use crate::out;
use theme_manager_client::ThemeManagerClient;

/// Switches the wallpaper-hint follow pipeline on or off.
pub(crate) async fn run(client: &ThemeManagerClient, enabled: bool, json: bool) -> Result<(), CliError> {
    let applied = client.set_follow_enabled(enabled).await?;
    if json {
        return out::json(&applied);
    }
    out::applied("follow", &applied);
    Ok(())
}
