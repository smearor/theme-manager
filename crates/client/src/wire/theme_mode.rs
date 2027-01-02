//! `ThemeModeWire` - the `ThemeMode` enum's wire shape.

use serde::Deserialize;
use serde::Serialize;
use theme_manager_model::ThemeMode;
use theme_manager_model::schema;

/// Wire decode for `ThemeMode` (the theme's preferred dark/light
/// choice).
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum ThemeModeWire {
    /// Follow the system's color scheme.
    System,
    /// Always dark.
    Dark,
    /// Always light.
    Light,
}

impl From<ThemeModeWire> for ThemeMode {
    fn from(wire: ThemeModeWire) -> Self {
        match wire {
            ThemeModeWire::System => ThemeMode::System,
            ThemeModeWire::Dark => ThemeMode::Dark,
            ThemeModeWire::Light => ThemeMode::Light,
        }
    }
}

impl cynic::Enum for ThemeModeWire {
    type SchemaType = schema::ThemeMode;
}

cynic::impl_coercions!(ThemeModeWire, schema::ThemeMode);
