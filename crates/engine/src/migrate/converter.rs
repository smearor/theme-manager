//! `--migrate-themes`: converts a launcher-era `themes.toml`
//! (`[[themes]]` with `css_files_*` + `[themes.colors.*]` 5-slot
//! colors) into the new schema (`~/.config/theme-manager/
//! themes.toml`) - §4.1 of the migration plan.

use crate::EngineError;
use crate::migrate::OldThemesFile;
use serde::Serialize;
use std::path::Path;
use std::path::PathBuf;
use theme_manager_model::Theme;

/// What a migration produced.
#[derive(Debug, Default)]
pub struct MigrationReport {
    /// The written `themes.toml` path.
    pub out_path: PathBuf,
    /// Themes converted.
    pub themes: usize,
    /// CSS files materialized under `themes/` next to the output.
    pub css_files: Vec<PathBuf>,
    /// Non-fatal issues (missing sources, guessed mappings).
    pub warnings: Vec<String>,
}

/// Converts the old document at `old_path` into a new-schema
/// `themes.toml` at `out_path`. Referenced CSS files are copied (or
/// concatenated, when a mode lists several) into `themes/` next to
/// the output and the `stylesheet` key points at the copy.
///
/// `wallpaper_theme` names become `scene = "<name>"` - the
/// launcher-internal names are not wallpaperd objects, so the mapping
/// is a 1:1 guess flagged in `warnings` for the manual §4.1 review.
pub fn migrate_themes(old_path: &Path, out_path: &Path) -> Result<MigrationReport, EngineError> {
    let document = std::fs::read_to_string(old_path)?;
    let old: OldThemesFile = toml::from_str(&document)?;
    let themes_dir = out_path.parent().unwrap_or_else(|| Path::new(".")).join("themes");
    let mut report = MigrationReport {
        out_path: out_path.to_path_buf(),
        warnings: Vec::new(),
        css_files: Vec::new(),
        themes: 0,
    };
    let mut themes = Vec::new();
    for old_theme in &old.themes {
        themes.push(old_theme.to_theme(&themes_dir, &mut report)?);
    }
    // Serialize through the same wire the loader parses, then prove
    // the output round-trips through `ThemesFile`.
    #[derive(Serialize)]
    struct Out {
        themes: Vec<Theme>,
    }
    let rendered = toml::to_string(&Out { themes: themes.clone() }).map_err(|e| EngineError::Io(std::io::Error::new(std::io::ErrorKind::InvalidData, e)))?;
    toml::from_str::<crate::ThemesFile>(&rendered)?;
    if let Some(parent) = out_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(out_path, rendered)?;
    report.themes = themes.len();
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::migrate_themes;
    use crate::Load;
    use crate::ThemesFile;
    use smearor_theme_model::NamedColor;
    use std::fs;
    use std::path::Path;
    use std::path::PathBuf;
    use theme_manager_model::Label;
    use theme_manager_model::NamedColors;
    use theme_manager_model::StyleMode;
    use theme_manager_model::ThemeFragment;
    use theme_manager_model::ThemeTarget;

    /// A temp sandbox per test run (no extra dev-deps).
    fn sandbox() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("tm-migrate-test-{}-{}", std::process::id(), uuid()));
        fs::create_dir_all(&dir).expect("sandbox");
        dir
    }

    fn uuid() -> u128 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or_default()
    }

    /// The production `configs/services/themes.toml` shape - two
    /// themes, multi-file css, a 5-slot palette and wallpaper_theme.
    fn old_doc(css_dir: &Path) -> String {
        format!(
            r##"
[[themes]]
name = "default"
description = "Default Smearor theme"
mode = "System"
css_files_dark = ["{0}/default-dark.css"]
css_files_light = ["{0}/default-light.css"]
preview_icon = "nf-md-palette"
wallpaper_theme = "Smearor"

[[themes]]
name = "Halloween"
description = "Spooky Halloween theme"
mode = "Dark"
css_files_dark = ["{0}/halloween.css"]
preview_icon = "nf-md-ghost"
wallpaper_theme = "Halloween"

[themes.colors.dark]
color_1 = "#ff6b00ff"
color_2 = "#8b00ffff"
color_3 = "#00ff00ff"
color_4 = "#ff0000ff"
color_5 = "#fff200ff"
"##,
            css_dir.display()
        )
    }

    #[test]
    fn converts_the_production_document() {
        let dir = sandbox();
        let css_dir = dir.join("css-src");
        fs::create_dir_all(&css_dir).expect("css dir");
        for name in ["default-dark.css", "default-light.css", "halloween.css"] {
            fs::write(css_dir.join(name), format!("/* {name} */\n")).expect("css");
        }
        let old_path = dir.join("old-themes.toml");
        fs::write(&old_path, old_doc(&css_dir)).expect("old doc");
        let out_path = dir.join("out").join("themes.toml");

        let report = migrate_themes(&old_path, &out_path).expect("migrate");
        assert_eq!(report.themes, 2);
        assert!(out_path.is_file());
        // The emitted TOML parses through the production loader.
        let file = ThemesFile::load(&out_path).expect("reparses");
        assert_eq!(file.themes.len(), 2);
        // Warnings flag the wallpaper scene guesses for manual review.
        assert_eq!(report.warnings.len(), 2);
        // CSS materialized under out/themes/ and referenced.
        for name in ["default-dark.css", "default-light.css", "halloween.css"] {
            assert!(dir.join("out/themes").join(name).is_file(), "copied {name}");
        }
    }

    #[test]
    fn five_slot_colors_become_theme_color_named_colors() {
        let dir = sandbox();
        let css_dir = dir.join("css-src");
        fs::create_dir_all(&css_dir).expect("css dir");
        fs::write(css_dir.join("halloween.css"), "/* x */").expect("css");
        let old_path = dir.join("old-themes.toml");
        let doc = format!(
            r##"
[[themes]]
name = "Halloween"
mode = "Dark"
css_files_dark = ["{0}/halloween.css"]
[themes.colors.dark]
color_1 = "#ff6b00ff"
color_2 = "#8b00ffff"
"##,
            css_dir.display()
        );
        fs::write(&old_path, doc).expect("old doc");
        let out_path = dir.join("themes.toml");
        migrate_themes(&old_path, &out_path).expect("migrate");

        let file = ThemesFile::load(&out_path).expect("reparses");
        let theme = file.themes.into_iter().next().expect("theme");
        let Some(ThemeFragment::Style(style)) = theme.fragments.values().next() else {
            panic!("expected a style fragment");
        };
        let target = ThemeTarget {
            label: Label::new("launcher").expect("label"),
            mode: StyleMode::Remember,
            overrides: NamedColors::default(),
        };
        let map = style.dark.named_colors_for(&target).as_map().clone();
        // The 5-slot -> theme_color_N merge the style provider pushes.
        assert_eq!(map.get(&NamedColor::new("theme_color_1")).map(String::as_str), Some("#ff6b00"));
        assert_eq!(map.get(&NamedColor::new("theme_color_2")).map(String::as_str), Some("#8b00ff"));
        assert!(!map.contains_key(&NamedColor::new("theme_color_3")));
    }

    #[test]
    fn multi_file_css_is_concatenated() {
        let dir = sandbox();
        let css_dir = dir.join("css-src");
        fs::create_dir_all(&css_dir).expect("css dir");
        fs::write(css_dir.join("a.css"), "/* A */\n").expect("a");
        fs::write(css_dir.join("b.css"), "/* B */\n").expect("b");
        let old_path = dir.join("old-themes.toml");
        let doc = format!(
            r##"
[[themes]]
name = "default"
css_files_dark = ["{0}/a.css", "{0}/b.css"]
"##,
            css_dir.display()
        );
        fs::write(&old_path, doc).expect("old doc");
        let out_path = dir.join("themes.toml");
        let report = migrate_themes(&old_path, &out_path).expect("migrate");

        let joined = dir.join("themes/default-dark.css");
        assert!(joined.is_file());
        let css = fs::read_to_string(&joined).expect("joined css");
        assert!(css.contains("/* A */") && css.contains("/* B */"));
        assert!(report.css_files.contains(&joined));
    }
}
