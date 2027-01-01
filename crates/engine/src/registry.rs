use crate::EngineError;
use crate::config::ThemesFile;
use crate::config::validate_theme;
use std::collections::BTreeMap;
use std::path::Path;
use theme_manager_model::Theme;
use theme_manager_model::ThemeName;

/// The `ThemeName → Theme` index built from `themes.toml`.
///
/// Validation runs at construction: duplicate names, empty
/// `fragments` maps and unparseable named colors are load errors
/// (`validate_theme` in `config::validate`).
#[derive(Debug, Default)]
pub struct ThemeRegistry {
    themes: BTreeMap<ThemeName, Theme>,
}

impl ThemeRegistry {
    /// Validates and indexes `themes`.
    pub fn new(themes: Vec<Theme>) -> Result<Self, EngineError> {
        let mut map = BTreeMap::new();
        for theme in themes {
            validate_theme(&theme)?;
            if map.contains_key(&theme.name) {
                return Err(EngineError::DuplicateThemeName { theme: theme.name.clone() });
            }
            map.insert(theme.name.clone(), theme);
        }
        Ok(Self { themes: map })
    }

    /// Loads `themes.toml` and builds the registry.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, EngineError> {
        Self::new(ThemesFile::load(path)?.themes)
    }

    /// The theme under `name`.
    pub fn get(&self, name: &ThemeName) -> Option<&Theme> {
        self.themes.get(name)
    }

    /// All themes in name order.
    pub fn iter(&self) -> impl Iterator<Item = &Theme> {
        self.themes.values()
    }

    /// The number of registered themes.
    pub fn len(&self) -> usize {
        self.themes.len()
    }

    /// `true` when no theme is registered.
    pub fn is_empty(&self) -> bool {
        self.themes.is_empty()
    }
}
