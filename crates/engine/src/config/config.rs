use crate::EngineError;
use crate::Load;
use crate::ThemeRegistry;
use crate::config::ConfigFile;
use crate::config::THEMES_FILE_NAME;
use smearor_commons_xdg::AppDirs;
use std::collections::BTreeMap;
use std::path::Path;
use std::path::PathBuf;
use theme_manager_model::Label;
use theme_manager_model::ThemeName;
use theme_manager_model::ThemeTarget;

/// The app name forming XDG path segments.
pub const APP_NAME: &str = "theme-manager";
/// The config file name inside the config directory.
pub const CONFIG_FILE_NAME: &str = "config.toml";
/// The packaged fallback config directory.
pub const SYSTEM_CONFIG_DIR: &str = "/usr/share/theme-manager";

/// The validated daemon configuration (§15).
#[derive(Debug)]
pub struct Config {
    /// Where `config.toml` was loaded from - the `Reload` target.
    pub source_path: Option<PathBuf>,
    /// The theme applied at startup.
    pub default_theme: Option<ThemeName>,
    /// The global follow kill-switch.
    pub follow_enabled: bool,
    /// Explicit `themes.toml` - `~` expanded, relative paths
    /// resolved against the config directory, `""` normalized away.
    pub themes_path: Option<PathBuf>,
    /// Targets keyed by label.
    pub targets: BTreeMap<Label, ThemeTarget>,
}

impl Config {
    /// Loads, parses and validates `dir/config.toml`.
    pub fn load_dir(dir: impl AsRef<Path>) -> Result<Self, EngineError> {
        Self::load(dir.as_ref().join(CONFIG_FILE_NAME))
    }

    /// The config-directory search order (§15): `./`, the XDG config
    /// dir, then the packaged `/usr/share` fallback.
    pub fn config_dirs() -> Vec<PathBuf> {
        let mut dirs = vec![PathBuf::from(".")];
        if let Some(dir) = AppDirs::new(APP_NAME).config_dir() {
            dirs.push(dir);
        }
        dirs.push(PathBuf::from(SYSTEM_CONFIG_DIR));
        dirs
    }

    /// The first dir in `dirs` containing `config.toml`.
    pub fn discover_config_dir(dirs: &[PathBuf]) -> Option<PathBuf> {
        dirs.iter().find(|dir| dir.join(CONFIG_FILE_NAME).is_file()).cloned()
    }

    /// `$XDG_CONFIG_HOME/theme-manager/config.toml` - the seed target
    /// when discovery finds nothing (`config.toml` relative when no
    /// base resolves).
    pub fn default_path() -> PathBuf {
        AppDirs::new(APP_NAME)
            .config_file(CONFIG_FILE_NAME)
            .unwrap_or_else(|| PathBuf::from(CONFIG_FILE_NAME))
    }

    /// Resolves the `themes.toml` location: `themes_override` (the
    /// daemon's `--themes` flag) wins over `config.themes_path`,
    /// which falls back to the sibling `themes.toml` next to
    /// `config.toml`.
    pub fn resolved_themes_path(&self, themes_override: Option<&Path>, config_path: &Path) -> PathBuf {
        themes_override.map(Path::to_path_buf).or_else(|| self.themes_path.clone()).unwrap_or_else(|| {
            config_path
                .parent()
                .map(|dir| dir.join(THEMES_FILE_NAME))
                .unwrap_or_else(|| PathBuf::from(THEMES_FILE_NAME))
        })
    }

    /// `default_theme` must name a registered theme - the
    /// config/themes cross-reference invariant.
    pub fn validate_default_theme(&self, registry: &ThemeRegistry) -> Result<(), EngineError> {
        if let Some(theme) = &self.default_theme
            && registry.get(theme).is_none()
        {
            return Err(EngineError::UnknownDefaultTheme { theme: theme.clone() });
        }
        Ok(())
    }

    /// `~` and `~user` normalization, same treatment as
    /// `StylesheetSource::File`.
    pub(super) fn expand_tilde(path: &Path) -> PathBuf {
        PathBuf::from(shellexpand::tilde(&path.display().to_string()).into_owned())
    }
}

impl Load for Config {
    /// Loads, parses and validates `path`.
    fn load(path: impl AsRef<Path>) -> Result<Self, EngineError> {
        let path = path.as_ref();
        ConfigFile::load(path)?.into_config(Some(path.to_path_buf()))
    }
}

#[cfg(test)]
mod tests {
    use crate::Config;

    #[test]
    fn discovery_prefers_the_first_dir_with_a_config() {
        let base = std::env::temp_dir().join(format!("theme-manager-discovery-{}", std::process::id()));
        let first = base.join("a");
        let second = base.join("b");
        std::fs::create_dir_all(&second).expect("mkdir");
        std::fs::write(second.join("config.toml"), "").expect("seed");
        assert_eq!(Config::discover_config_dir(&[first, second.clone()]), Some(second));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn discovery_returns_none_without_a_config() {
        let base = std::env::temp_dir().join(format!("theme-manager-discovery-none-{}", std::process::id()));
        assert_eq!(Config::discover_config_dir(&[base]), None);
    }
}
