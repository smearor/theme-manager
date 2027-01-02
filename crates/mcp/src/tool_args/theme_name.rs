//! `ThemeNameArgs` - argument of `theme_get`, `theme_set` and
//! `theme_preview`.

use schemars::JsonSchema;
use serde::Deserialize;
use theme_manager_model::ThemeName;

/// The theme name to look up, apply or preview.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct ThemeNameArgs {
    /// The configured theme's unique name.
    pub name: ThemeName,
}
