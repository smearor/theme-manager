use crate::ModelError;
use crate::NamedColors;
use crate::StylesheetSource;
use crate::ThemePalette;
use crate::ThemeTarget;
use crate::Validation;
use serde::Deserialize;
use serde::Serialize;
use tracing::warn;

/// One resolved styling step for the `io.smearor.Style1` channel:
/// named colors + palette + optional stylesheet, pushed together
/// per target.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StyleSet {
    /// libadwaita/app named-color overrides (`accent_color`,
    /// `window_bg_color`, ...).
    #[serde(skip_serializing_if = "NamedColors::is_empty")]
    pub named_colors: NamedColors,
    /// The 5-slot Smearor palette - merged into `named_colors` as
    /// `theme_color_1..5` before the push.
    #[serde(skip_serializing_if = "ThemePalette::is_empty")]
    pub palette: ThemePalette,
    /// Optional stylesheet pushed via the `Stylesheet` property.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stylesheet: Option<StylesheetSource>,
}

impl StyleSet {
    /// The `set_named_colors` payload for one target (§4.2): theme
    /// colors, the palette merged in as `theme_color_1..5`, then the
    /// target's permanent overrides - later layers win.
    pub fn named_colors_for(&self, target: &ThemeTarget) -> NamedColors {
        let mut map = self.palette.merge_into(&self.named_colors).as_map().clone();
        for (name, color) in target.overrides.as_map() {
            map.insert(name.clone(), color.clone());
        }
        NamedColors::from(map)
    }
}

/// A style set validates its named colors; a missing `stylesheet`
/// file is a warning, not an error - files may appear later.
impl Validation for StyleSet {
    type Context = str;

    fn validate(&self, owner: &str) -> Result<(), ModelError> {
        self.named_colors.validate(owner)?;
        if let Some(StylesheetSource::File(path)) = &self.stylesheet
            && !path.exists()
        {
            warn!(owner, path = %path.display(), "stylesheet file does not exist (yet)");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::StyleSet;
    use crate::Label;
    use crate::NamedColors;
    use crate::StyleMode;
    use crate::ThemePalette;
    use crate::ThemeTarget;
    use smearor_theme_model::NamedColor;
    use std::collections::BTreeMap;

    #[test]
    fn overrides_win_over_palette_which_wins_over_theme() {
        let set = StyleSet {
            named_colors: NamedColors::from(BTreeMap::from([
                ("accent_color".to_string(), "#111111".to_string()),
                ("window_bg_color".to_string(), "#222222".to_string()),
            ])),
            palette: toml::from_str::<ThemePalette>(r##"color_1 = "#333333""##).expect("palette"),
            stylesheet: None,
        };
        let target = ThemeTarget {
            label: Label::new("photo-book").expect("label"),
            mode: StyleMode::Fixed,
            overrides: NamedColors::from(BTreeMap::from([("accent_color".to_string(), "#444444".to_string())])),
        };
        let map = set.named_colors_for(&target).as_map().clone();
        assert_eq!(map.get(&NamedColor::new("accent_color")).map(String::as_str), Some("#444444"));
        assert_eq!(map.get(&NamedColor::new("window_bg_color")).map(String::as_str), Some("#222222"));
        assert_eq!(map.get(&NamedColor::new("theme_color_1")).map(String::as_str), Some("#333333"));
    }
}
