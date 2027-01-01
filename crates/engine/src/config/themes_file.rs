use serde::Deserialize;
use theme_manager_model::Theme;

/// The raw `themes.toml` shape: the `[[themes]]` array.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct ThemesFile {
    /// All declared themes.
    pub themes: Vec<Theme>,
}
