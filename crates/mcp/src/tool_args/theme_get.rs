//! `ThemeGetArgs` - argument of `theme_get`.

use schemars::JsonSchema;
use serde::Deserialize;
use theme_manager_model::ThemeName;

/// The theme name to show - `None` resolves to the currently applied
/// theme (§3.6: `theme_get` serves both the "active theme" and the
/// "theme detail" rows).
#[derive(Debug, Deserialize, JsonSchema)]
pub struct ThemeGetArgs {
    /// The configured theme's unique name; omit for the current one.
    #[serde(default)]
    pub name: Option<ThemeName>,
}
