use crate::FollowConfig;
use crate::HyprlandFragment;
use crate::ModelError;
use crate::PortalFragment;
use crate::ProviderName;
use crate::StyleFragment;
use crate::ThemeFragment;
use crate::ThemeMode;
use crate::ThemeName;
use crate::WallpaperRef;
use serde::Deserialize;
use serde::Deserializer;
use serde::Serialize;
use serde::Serializer;
use serde::de::Error as _;
use serde::de::IgnoredAny;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// A complete theme: metadata plus one `ThemeFragment` per provider
/// channel, keyed by `ProviderName` (§4).
///
/// Wire shape: provider keys sit at the theme-table level
/// (`[themes.style.dark]`, `[themes.hyprland.dark]`, ...) next to the
/// metadata fields; unknown keys are rejected.
#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    /// Unique theme name.
    pub name: ThemeName,
    /// Human-readable description for pickers.
    pub description: String,
    /// Preferred scheme resolution (system/dark/light).
    pub mode: ThemeMode,
    /// Icon name for previews (`nf-md-*`).
    pub preview_icon: Option<String>,
    /// Preview image path (`~` normalized at load).
    pub preview_image_path: Option<PathBuf>,
    /// Provider fragments keyed by provider name.
    pub fragments: BTreeMap<ProviderName, ThemeFragment>,
    /// Follow-mode opt-in for wallpaper hints.
    pub follow: FollowConfig,
}

impl Theme {
    /// The providers this theme has fragments for, in plan order.
    pub fn providers(&self) -> Vec<ProviderName> {
        self.fragments.keys().cloned().collect()
    }
}

/// Serde wire shape of a theme table: metadata fields plus one
/// optional table per known provider; unknown keys land in `extra`
/// and are rejected during conversion.
#[derive(Debug, Serialize, Deserialize)]
struct ThemeWire {
    name: ThemeName,
    #[serde(default)]
    description: String,
    #[serde(default)]
    mode: ThemeMode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    preview_icon: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    preview_image_path: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    style: Option<StyleFragment>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    hyprland: Option<HyprlandFragment>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    wallpaper: Option<WallpaperRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    portal: Option<PortalFragment>,
    #[serde(default, skip_serializing_if = "is_default")]
    follow: FollowConfig,
    #[serde(flatten, skip_serializing)]
    extra: BTreeMap<String, IgnoredAny>,
}

fn is_default<T: Default + PartialEq>(value: &T) -> bool {
    value == &T::default()
}

impl TryFrom<ThemeWire> for Theme {
    type Error = ModelError;

    fn try_from(wire: ThemeWire) -> Result<Self, Self::Error> {
        if let Some(key) = wire.extra.keys().next() {
            return Err(ModelError::UnknownProvider { key: key.clone() });
        }
        let mut fragments = BTreeMap::new();
        if let Some(fragment) = wire.style {
            fragments.insert(ProviderName::style(), ThemeFragment::Style(Box::new(fragment)));
        }
        if let Some(fragment) = wire.hyprland {
            fragments.insert(ProviderName::hyprland(), ThemeFragment::Hyprland(fragment));
        }
        if let Some(fragment) = wire.wallpaper {
            fragments.insert(ProviderName::wallpaper(), ThemeFragment::Wallpaper(fragment));
        }
        if let Some(fragment) = wire.portal {
            fragments.insert(ProviderName::portal(), ThemeFragment::Portal(fragment));
        }
        Ok(Theme {
            name: wire.name,
            description: wire.description,
            mode: wire.mode,
            preview_icon: wire.preview_icon,
            preview_image_path: wire.preview_image_path,
            fragments,
            follow: wire.follow,
        })
    }
}

impl From<Theme> for ThemeWire {
    fn from(theme: Theme) -> Self {
        let mut wire = ThemeWire {
            name: theme.name,
            description: theme.description,
            mode: theme.mode,
            preview_icon: theme.preview_icon,
            preview_image_path: theme.preview_image_path,
            style: None,
            hyprland: None,
            wallpaper: None,
            portal: None,
            follow: theme.follow,
            extra: BTreeMap::new(),
        };
        for fragment in theme.fragments.into_values() {
            match fragment {
                ThemeFragment::Style(fragment) => wire.style = Some(*fragment),
                ThemeFragment::Hyprland(fragment) => wire.hyprland = Some(fragment),
                ThemeFragment::Wallpaper(fragment) => wire.wallpaper = Some(fragment),
                ThemeFragment::Portal(fragment) => wire.portal = Some(fragment),
            }
        }
        wire
    }
}

impl<'de> Deserialize<'de> for Theme {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Theme::try_from(ThemeWire::deserialize(deserializer)?).map_err(D::Error::custom)
    }
}

impl Serialize for Theme {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        ThemeWire::from(self.clone()).serialize(serializer)
    }
}

#[cfg(test)]
mod tests {
    use super::Theme;
    use crate::ThemeFragment;

    const HALLOWEEN: &str = r##"
name = "Halloween"
description = "Spooky Halloween theme"
mode = "dark"
preview_icon = "nf-md-ghost"

[style.dark]
named_colors = { accent_color = "#ff6b00", window_bg_color = "#1a0f00" }
palette = { color_1 = "#ff6b00ff" }

[hyprland.dark]
keywords = { "general:col.active_border" = "rgba(ff6b00ee)" }

[wallpaper]
scene = "Halloween"

[follow]
enabled = true
"##;

    #[test]
    fn parses_a_full_theme() {
        let theme: Theme = toml::from_str(HALLOWEEN).expect("theme parses");
        assert_eq!(theme.name.as_str(), "Halloween");
        assert_eq!(theme.providers().len(), 3);
        assert!(theme.follow.enabled);
        assert!(matches!(theme.fragments.values().next(), Some(ThemeFragment::Hyprland(_))));
    }

    #[test]
    fn rejects_unknown_provider_keys() {
        let bad = HALLOWEEN.to_string() + "\n[qt]\nkeywords = {}\n";
        assert!(toml::from_str::<Theme>(&bad).is_err());
    }

    #[test]
    fn theme_round_trips() {
        let theme: Theme = toml::from_str(HALLOWEEN).expect("parse");
        let serialized = toml::to_string(&theme).expect("serialize");
        let reparsed: Theme = toml::from_str(&serialized).expect("reparse");
        assert_eq!(theme, reparsed);
    }
}
