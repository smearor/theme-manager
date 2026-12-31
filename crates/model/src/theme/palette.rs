use crate::ThemeColorSlot;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_color::Palette;
use smearor_theme_model::NamedColor;
use smearor_theme_model::NamedColors;

/// The five `--theme-color-*` palette slots Smearor widgets consume.
///
/// A thin wrapper over [`Palette`] - the `themes.toml` map
/// `{ color_1 = "#...", ... }` deserializes straight into it, so every
/// `io.smearor` color notation (hex, `rgb()/rgba()`, `hsl()/hsla()`,
/// `oklab()/oklch()`, `color-mix()`, named colors) parses at
/// deserialization time and an invalid slot is a load error, not an
/// apply-time surprise.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ThemePalette(Palette<ThemeColorSlot, f64>);

impl ThemePalette {
    /// `theme_color_N`-keyed entries for the `NamedColors` merge the
    /// style provider performs before pushing (Phase 2), in slot
    /// declaration order.
    pub fn entries(&self) -> impl Iterator<Item = (NamedColor, String)> + '_ {
        self.0
            .ordered()
            .filter_map(|(slot, color)| color.map(|color| (slot.named_color(), color.to_string())))
    }

    /// Merges the palette into a `NamedColors` map - palette entries
    /// win over same-named entries already present.
    pub fn merge_into(&self, named_colors: &NamedColors) -> NamedColors {
        let mut map = named_colors.as_map().clone();
        for (name, color) in self.entries() {
            map.insert(name, color);
        }
        NamedColors::from(map)
    }

    /// The underlying slot palette - `get`, `ordered`, `missing`,
    /// `is_complete` and `map_colors` for previews and channel
    /// conversion.
    pub fn palette(&self) -> &Palette<ThemeColorSlot, f64> {
        &self.0
    }

    /// `true` when all five slots are unset.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl From<Palette<ThemeColorSlot, f64>> for ThemePalette {
    fn from(palette: Palette<ThemeColorSlot, f64>) -> Self {
        Self(palette)
    }
}

impl From<ThemePalette> for Palette<ThemeColorSlot, f64> {
    fn from(palette: ThemePalette) -> Self {
        palette.0
    }
}

#[cfg(test)]
mod tests {
    use super::ThemePalette;
    use crate::ThemeColorSlot;
    use smearor_theme_model::NamedColors;
    use std::collections::BTreeMap;

    #[test]
    fn parses_valid_color_notations() {
        let palette: ThemePalette = toml::from_str(
            r##"
            color_1 = "#ff6b00ff"
            color_2 = "rgba(139, 0, 255, 1)"
            color_3 = "hsl(120, 100%, 50%)"
            "##,
        )
        .expect("valid palette");
        let entries: Vec<_> = palette.entries().collect();
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0].0.as_str(), "theme_color_1");
    }

    #[test]
    fn rejects_invalid_color() {
        let result: Result<ThemePalette, _> = toml::from_str(r##"color_1 = "not-a-color""##);
        assert!(result.is_err());
    }

    #[test]
    fn rejects_unknown_slot() {
        let result: Result<ThemePalette, _> = toml::from_str(r##"color_9 = "#ff6b00ff""##);
        assert!(result.is_err());
    }

    #[test]
    fn merges_palette_into_named_colors() {
        let palette: ThemePalette = toml::from_str(r##"color_1 = "#ff6b00ff""##).expect("valid");
        let named_colors = NamedColors::from(BTreeMap::from([("accent_color".to_string(), "#8839ef".to_string())]));
        let merged = palette.merge_into(&named_colors);
        assert!(merged.as_map().contains_key("accent_color"));
        assert!(merged.as_map().contains_key("theme_color_1"));
    }

    #[test]
    fn ordered_and_missing_follow_declaration_order() {
        let palette: ThemePalette = toml::from_str(r##"color_3 = "#ff6b00ff""##).expect("valid");
        assert_eq!(palette.palette().missing().len(), 4);
        let slots: Vec<ThemeColorSlot> = palette.palette().ordered().filter(|(_, color)| color.is_some()).map(|(slot, _)| slot).collect();
        assert_eq!(slots, vec![ThemeColorSlot::Color3]);
    }
}
