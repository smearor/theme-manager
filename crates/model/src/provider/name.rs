use crate::ModelError;
use serde::Deserialize;
use serde::Serialize;
use std::fmt;
use std::str::FromStr;

/// The theming channel a provider answers to (§3). Also the
/// `fragments`-map key of `themes.toml` - parsing is keyed, never
/// untagged (§17.5.0); unknown keys are rejected via
/// [`ModelError::UnknownProvider`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::Enum))]
pub enum ProviderName {
    /// `io.smearor.Style1` rollout channel (named colors, palette,
    /// stylesheet per target).
    Style,
    /// `hyprland-ctld` keyword batch (border colors, decoration).
    Hyprland,
    /// `wallpaperd` object activation (scene/playlist/item).
    Wallpaper,
    /// xdg-desktop-portal `color-scheme` write (Flatpak/Qt reach).
    Portal,
}

impl ProviderName {
    /// Every provider channel (validation and plan order).
    pub const ALL: [ProviderName; 4] = [Self::Style, Self::Hyprland, Self::Wallpaper, Self::Portal];

    /// The stable wire key (`fragments`-map key in `themes.toml`).
    pub fn as_str(&self) -> &'static str {
        match self {
            ProviderName::Style => "style",
            ProviderName::Hyprland => "hyprland",
            ProviderName::Wallpaper => "wallpaper",
            ProviderName::Portal => "portal",
        }
    }
}

/// Plan order is the alphabetical order of the wire keys - the same
/// sequence the `fragments`-map produced when names were strings.
impl Ord for ProviderName {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.as_str().cmp(other.as_str())
    }
}

impl PartialOrd for ProviderName {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for ProviderName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for ProviderName {
    type Err = ModelError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .iter()
            .find(|provider| provider.as_str() == value)
            .copied()
            .ok_or_else(|| ModelError::UnknownProvider { key: value.to_string() })
    }
}
