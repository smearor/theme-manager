use serde::Deserialize;
use std::path::PathBuf;
use theme_manager_model::ThemeName;
use theme_manager_model::ThemeTarget;

/// The raw `config.toml` shape (§15).
///
/// All fields optional - a bare file is a valid config; validation
/// into [`Config`](crate::Config) happens in
/// [`into_config`](ConfigFile::into_config).
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct ConfigFile {
    /// The theme applied at startup (absent = no startup apply).
    pub default_theme: Option<ThemeName>,
    /// The global follow kill-switch (absent = enabled - per-target
    /// `follow` and per-theme opt-in still gate the pipeline).
    pub follow_enabled: bool,
    /// Explicit `themes.toml` location; absent/empty = the sibling
    /// `themes.toml` next to `config.toml`.
    pub themes_path: Option<PathBuf>,
    /// `[[targets]]` entries - PM labels with their `StyleMode`.
    pub targets: Vec<ThemeTarget>,
}

impl Default for ConfigFile {
    fn default() -> Self {
        Self {
            default_theme: None,
            follow_enabled: true,
            themes_path: None,
            targets: Vec::new(),
        }
    }
}
