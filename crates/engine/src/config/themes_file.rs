use crate::EngineError;
use crate::Load;
use serde::Deserialize;
use std::path::Path;
use std::str::FromStr;
use theme_manager_model::Theme;

/// The themes file name inside the config directory.
pub const THEMES_FILE_NAME: &str = "themes.toml";

/// The raw `themes.toml` shape: the `[[themes]]` array.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct ThemesFile {
    /// All declared themes.
    pub themes: Vec<Theme>,
}

impl Load for ThemesFile {
    /// Loads `themes.toml` from a file path.
    fn load(path: impl AsRef<Path>) -> Result<Self, EngineError> {
        std::fs::read_to_string(path.as_ref())?.parse()
    }
}

impl FromStr for ThemesFile {
    type Err = EngineError;

    /// Parses a TOML document into the raw themes shape.
    fn from_str(document: &str) -> Result<Self, Self::Err> {
        Ok(toml::from_str(document)?)
    }
}
