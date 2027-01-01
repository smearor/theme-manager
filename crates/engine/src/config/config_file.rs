use crate::EngineError;
use crate::Load;
use crate::config::Config;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;
use std::path::PathBuf;
use std::str::FromStr;
use theme_manager_model::ThemeName;
use theme_manager_model::ThemeTarget;
use theme_manager_model::Validation;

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

impl ConfigFile {
    /// Validates the raw shape into [`Config`]: duplicate target
    /// labels and unparseable override colors are errors.
    pub fn into_config(self, source_path: Option<PathBuf>) -> Result<Config, EngineError> {
        let mut targets = BTreeMap::new();
        for target in self.targets {
            target.overrides.validate(&format!("target '{}'", target.label))?;
            if targets.contains_key(&target.label) {
                return Err(EngineError::DuplicateTargetLabel { label: target.label });
            }
            targets.insert(target.label.clone(), target);
        }
        let themes_path = self
            .themes_path
            .filter(|path| !path.as_os_str().is_empty())
            .map(|path| Config::expand_tilde(&path))
            .map(|path| {
                if path.is_relative() {
                    source_path
                        .as_ref()
                        .and_then(|source| source.parent().map(|dir| dir.join(&path)))
                        .unwrap_or(path)
                } else {
                    path
                }
            });
        Ok(Config {
            source_path,
            default_theme: self.default_theme,
            follow_enabled: self.follow_enabled,
            themes_path,
            targets,
        })
    }
}

impl FromStr for ConfigFile {
    type Err = EngineError;

    /// Parses a TOML document into the raw config shape.
    fn from_str(document: &str) -> Result<Self, Self::Err> {
        Ok(toml::from_str(document)?)
    }
}

impl Load for ConfigFile {
    /// Loads `config.toml` from a file path.
    fn load(path: impl AsRef<Path>) -> Result<Self, EngineError> {
        std::fs::read_to_string(path.as_ref())?.parse()
    }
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
