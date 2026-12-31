use crate::ModelError;
use serde::Deserialize;
use serde::Serialize;
use std::fmt;
use std::str::FromStr;

/// The stable key of a theming channel (`"style"`, `"hyprland"`,
/// `"wallpaper"`, `"portal"`). Also the `fragments`-map key of
/// `themes.toml` - parsing is keyed, never untagged (§17.5.0).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ProviderName(String);

impl ProviderName {
    /// Canonical key of the `io.smearor.Style1` channel.
    pub const STYLE: &'static str = "style";
    /// Canonical key of the `hyprland-ctld` channel.
    pub const HYPRLAND: &'static str = "hyprland";
    /// Canonical key of the `wallpaperd` channel.
    pub const WALLPAPER: &'static str = "wallpaper";
    /// Canonical key of the xdg-desktop-portal channel.
    pub const PORTAL: &'static str = "portal";
    /// Every canonical provider key (validation and plan order).
    pub const KNOWN: &'static [&'static str] = &[Self::STYLE, Self::HYPRLAND, Self::WALLPAPER, Self::PORTAL];

    /// Creates a provider name; rejects empty input.
    pub fn new(name: impl Into<String>) -> Result<Self, ModelError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(ModelError::EmptyName { kind: "ProviderName" });
        }
        Ok(Self(name))
    }

    /// `ProviderName::new(ProviderName::STYLE)` - infallible.
    pub fn style() -> Self {
        Self(Self::STYLE.to_string())
    }

    /// `ProviderName::new(ProviderName::HYPRLAND)` - infallible.
    pub fn hyprland() -> Self {
        Self(Self::HYPRLAND.to_string())
    }

    /// `ProviderName::new(ProviderName::WALLPAPER)` - infallible.
    pub fn wallpaper() -> Self {
        Self(Self::WALLPAPER.to_string())
    }

    /// `ProviderName::new(ProviderName::PORTAL)` - infallible.
    pub fn portal() -> Self {
        Self(Self::PORTAL.to_string())
    }

    /// The name as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for ProviderName {
    type Error = ModelError;

    fn try_from(name: String) -> Result<Self, Self::Error> {
        Self::new(name)
    }
}

impl From<ProviderName> for String {
    fn from(name: ProviderName) -> Self {
        name.0
    }
}

impl fmt::Display for ProviderName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl FromStr for ProviderName {
    type Err = ModelError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::new(value)
    }
}
