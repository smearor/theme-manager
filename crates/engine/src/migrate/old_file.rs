//! The pre-migration `themes.toml` shape (`configs/services/
//! themes.toml` from the launcher theme-service era) - read-only
//! model for `--migrate-themes`; the conversion itself lives here as
//! `OldTheme` methods (`into_theme`/`style_set`/`stylesheet_for`/
//! `theme_mode`).

use crate::EngineError;
use crate::migrate::MigrationReport;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;
use std::path::PathBuf;
use theme_manager_model::DualMode;
use theme_manager_model::FollowConfig;
use theme_manager_model::NamedColors;
use theme_manager_model::ProviderName;
use theme_manager_model::SceneId;
use theme_manager_model::StyleSet;
use theme_manager_model::StylesheetSource;
use theme_manager_model::Theme;
use theme_manager_model::ThemeFragment;
use theme_manager_model::ThemeMode;
use theme_manager_model::ThemeName;
use theme_manager_model::ThemePalette;
use theme_manager_model::Validation;
use theme_manager_model::WallpaperFragment;

/// The old document: a `[[themes]]` array.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct OldThemesFile {
    /// All declared themes.
    pub themes: Vec<OldTheme>,
}

/// One old-format theme entry.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct OldTheme {
    /// Theme name.
    pub name: String,
    /// Human description.
    pub description: String,
    /// `System` | `Dark` | `Light` (title case in the old files).
    pub mode: String,
    /// Optional nerd-font preview icon.
    pub preview_icon: Option<String>,
    /// Optional preview image path.
    pub preview_image_path: Option<String>,
    /// CSS files applied in dark mode (concatenated by the old service).
    pub css_files_dark: Vec<String>,
    /// CSS files applied in light mode.
    pub css_files_light: Vec<String>,
    /// Launcher-internal wallpaper theme name - mapped to a
    /// wallpaperd `scene` on a best-effort basis (§4.1 manual step).
    pub wallpaper_theme: Option<String>,
    /// The 5-slot palette, optionally split per mode.
    pub colors: OldColors,
}

impl OldTheme {
    /// Converts this entry into a new-schema `Theme`: css files become
    /// per-mode `stylesheet`s (materialized under `themes_dir`),
    /// `colors` becomes the mode-resolved `palette` and
    /// `wallpaper_theme` becomes a `scene` flagged in `warnings` for
    /// the §4.1 manual mapping review.
    pub fn to_theme(&self, themes_dir: &Path, report: &mut MigrationReport) -> Result<Theme, EngineError> {
        let mut fragments: BTreeMap<ProviderName, ThemeFragment> = BTreeMap::new();
        let dark_set = self.style_set("dark", themes_dir, report)?;
        let light_set = self.style_set("light", themes_dir, report)?;
        if dark_set.is_some() || light_set.is_some() {
            let dark = dark_set.or_else(|| light_set.clone()).unwrap_or_default();
            fragments.insert(ProviderName::Style, ThemeFragment::Style(Box::new(DualMode { dark, light: light_set })));
        }
        if let Some(name) = &self.wallpaper_theme {
            fragments.insert(
                ProviderName::Wallpaper,
                ThemeFragment::Wallpaper(WallpaperFragment {
                    scene: Some(SceneId::new(name.clone())?),
                    playlist: None,
                    item: None,
                }),
            );
            report.warnings.push(format!(
                "theme '{}': wallpaper_theme '{name}' mapped to scene - verify the wallpaperd scene/playlist name (§4.1 manual step)",
                self.name
            ));
        }
        let theme = Theme {
            name: ThemeName::new(self.name.clone())?,
            description: self.description.clone(),
            mode: self.theme_mode(report),
            preview_icon: self.preview_icon.clone(),
            preview_image_path: self
                .preview_image_path
                .as_ref()
                .filter(|p| !p.is_empty())
                .map(|p| PathBuf::from(shellexpand::tilde(p).into_owned())),
            fragments,
            follow: FollowConfig::default(),
        };
        theme.validate(&())?;
        Ok(theme)
    }

    /// The mode-resolved `StyleSet` for one side - `None` when neither
    /// a palette nor css files exist for it.
    fn style_set(&self, mode: &str, themes_dir: &Path, report: &mut MigrationReport) -> Result<Option<StyleSet>, EngineError> {
        let css_files = if mode == "dark" { &self.css_files_dark } else { &self.css_files_light };
        let palette = self.colors.palette_for(mode)?;
        let stylesheet = self.stylesheet_for(mode, css_files, themes_dir, report);
        if palette.is_none() && stylesheet.is_none() {
            return Ok(None);
        }
        Ok(Some(StyleSet {
            named_colors: NamedColors::default(),
            palette: palette.unwrap_or_default(),
            stylesheet,
        }))
    }

    /// Builds the `stylesheet` source for a css file list: every
    /// readable file is materialized under `themes/` (several files
    /// are concatenated - the old service applied them in order); a
    /// missing file keeps its original path and lands in `warnings`.
    fn stylesheet_for(&self, mode: &str, css_files: &[String], themes_dir: &Path, report: &mut MigrationReport) -> Option<StylesheetSource> {
        let expanded: Vec<PathBuf> = css_files.iter().map(|p| PathBuf::from(shellexpand::tilde(p).into_owned())).collect();
        if expanded.is_empty() {
            return None;
        }
        let mut readable: Vec<(PathBuf, String)> = Vec::new();
        for path in &expanded {
            match std::fs::read_to_string(path) {
                Ok(css) => readable.push((path.clone(), css)),
                Err(error) => report.warnings.push(format!(
                    "theme '{}' {mode}: cannot read {} ({error}) - stylesheet keeps the original path",
                    self.name,
                    path.display()
                )),
            }
        }
        if readable.len() != expanded.len() {
            return Some(StylesheetSource::File(expanded[0].clone()));
        }
        let (dest, body) = if readable.len() == 1 {
            (themes_dir.join(readable[0].0.file_name().unwrap_or_default()), readable[0].1.clone())
        } else {
            let slug = self.name.to_lowercase().replace(' ', "-");
            (
                themes_dir.join(format!("{slug}-{mode}.css")),
                readable.into_iter().map(|(_, css)| css).collect::<Vec<_>>().join("\n"),
            )
        };
        if let Err(error) = std::fs::create_dir_all(themes_dir).and_then(|_| std::fs::write(&dest, &body)) {
            report.warnings.push(format!(
                "theme '{}' {mode}: cannot materialize {} ({error}) - stylesheet keeps the original path",
                self.name,
                dest.display()
            ));
            return Some(StylesheetSource::File(expanded[0].clone()));
        }
        report.css_files.push(dest.clone());
        Some(StylesheetSource::File(dest))
    }

    /// `System`/`Dark`/`Light` (old title-case) → `ThemeMode`.
    fn theme_mode(&self, report: &mut MigrationReport) -> ThemeMode {
        match self.mode.to_lowercase().as_str() {
            "dark" => ThemeMode::Dark,
            "light" => ThemeMode::Light,
            "system" | "" => ThemeMode::System,
            other => {
                report
                    .warnings
                    .push(format!("theme '{}': unknown mode '{other}' - defaulted to system", self.name));
                ThemeMode::System
            }
        }
    }
}

/// The old `[themes.colors]` table: `[themes.colors.dark]` /
/// `[themes.colors.light]` sub-tables, or bare `color_N` keys shared
/// across modes (captured by `flatten`).
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct OldColors {
    /// Dark-mode slot colors.
    pub dark: Option<ThemePalette>,
    /// Light-mode slot colors.
    pub light: Option<ThemePalette>,
    /// Bare `color_N` entries directly under `[themes.colors]`.
    #[serde(flatten)]
    pub shared: Option<toml::Value>,
}

impl OldColors {
    /// The palette for `mode` - the mode-specific table wins, else
    /// bare `color_N` keys shared across modes.
    pub fn palette_for(&self, mode: &str) -> Result<Option<ThemePalette>, toml::de::Error> {
        let specific = match mode {
            "dark" => &self.dark,
            _ => &self.light,
        };
        if specific.is_some() {
            return Ok(specific.clone());
        }
        match &self.shared {
            Some(toml::Value::Table(table)) => {
                let slots: toml::map::Map<String, toml::Value> = table
                    .iter()
                    .filter(|(key, _)| key.starts_with("color_"))
                    .map(|(key, value)| (key.clone(), value.clone()))
                    .collect();
                if slots.is_empty() {
                    return Ok(None);
                }
                Ok(Some(ThemePalette::deserialize(toml::Value::Table(slots))?))
            }
            _ => Ok(None),
        }
    }
}
