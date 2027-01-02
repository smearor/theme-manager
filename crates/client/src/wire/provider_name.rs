//! `ProviderNameWire` - the `ProviderName` enum's wire shape.

use serde::Deserialize;
use serde::Serialize;
use theme_manager_model::ProviderName;
use theme_manager_model::schema;

/// Wire decode for `ProviderName` (the theming channel a provider
/// answers to).
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum ProviderNameWire {
    /// `io.smearor.Style1` rollout channel.
    Style,
    /// `hyprland-ctld` keyword batch.
    Hyprland,
    /// `wallpaperd` object activation.
    Wallpaper,
    /// xdg-desktop-portal `color-scheme` write.
    Portal,
}

impl From<ProviderNameWire> for ProviderName {
    fn from(wire: ProviderNameWire) -> Self {
        match wire {
            ProviderNameWire::Style => ProviderName::Style,
            ProviderNameWire::Hyprland => ProviderName::Hyprland,
            ProviderNameWire::Wallpaper => ProviderName::Wallpaper,
            ProviderNameWire::Portal => ProviderName::Portal,
        }
    }
}

impl cynic::Enum for ProviderNameWire {
    type SchemaType = schema::ProviderName;
}

cynic::impl_coercions!(ProviderNameWire, schema::ProviderName);
