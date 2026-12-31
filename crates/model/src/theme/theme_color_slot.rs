use smearor_commons_color::PaletteDefinition;
use smearor_commons_color::palette_definition;
use smearor_theme_model::NamedColor;

palette_definition! {
    /// The five `--theme-color-*` palette slots Smearor widgets
    /// consume (§4.2).
    ///
    /// `name()` is the slot's `NamedColors` key (`theme_color_N`) -
    /// the `themes.toml` wire key is the shorter `color_N` via serde
    /// rename.
    pub enum ThemeColorSlot {
        /// Slot 1 - primary accent (`theme_color_1` / `--theme-color-1`).
        #[serde(rename = "color_1")]
        Color1 => "theme_color_1",
        /// Slot 2 (`theme_color_2` / `--theme-color-2`).
        #[serde(rename = "color_2")]
        Color2 => "theme_color_2",
        /// Slot 3 (`theme_color_3` / `--theme-color-3`).
        #[serde(rename = "color_3")]
        Color3 => "theme_color_3",
        /// Slot 4 (`theme_color_4` / `--theme-color-4`).
        #[serde(rename = "color_4")]
        Color4 => "theme_color_4",
        /// Slot 5 (`theme_color_5` / `--theme-color-5`).
        #[serde(rename = "color_5")]
        Color5 => "theme_color_5"
    }
}

impl ThemeColorSlot {
    /// The `NamedColors` key this slot merges under.
    pub fn named_color(&self) -> NamedColor {
        NamedColor::new(self.name())
    }
}
