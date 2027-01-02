//! `list` - the `themes` query's runner.

use crate::error::CliError;
use crate::out;
use theme_manager_client::ThemeManagerClient;

/// Lists every configured theme - table by default, one detail
/// block per theme with `--verbose` (the §3.6 theme-detail row).
pub(crate) async fn run(client: &ThemeManagerClient, verbose: bool, json: bool) -> Result<(), CliError> {
    let themes = client.list_themes().await?;
    if json {
        return out::json(&themes);
    }
    if verbose {
        out::themes_verbose(&themes);
    } else {
        out::themes(&themes);
    }
    Ok(())
}
