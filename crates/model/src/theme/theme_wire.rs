use crate::FollowConfig;
use crate::HyprlandFragment;
use crate::ModelError;
use crate::PortalFragment;
use crate::ProviderName;
use crate::StyleFragment;
use crate::Theme;
use crate::ThemeFragment;
use crate::ThemeMode;
use crate::ThemeName;
use crate::WallpaperFragment;
use serde::Deserialize;
use serde::Serialize;
use serde::de::IgnoredAny;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Serde wire shape of a theme table: metadata fields plus one
/// optional table per known provider; unknown keys land in `extra`
/// and are rejected during conversion.
#[derive(Debug, Serialize, Deserialize)]
pub(super) struct ThemeWire {
    pub(super) name: ThemeName,
    #[serde(default)]
    pub(super) description: String,
    #[serde(default)]
    pub(super) mode: ThemeMode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) preview_icon: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) preview_image_path: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) style: Option<StyleFragment>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) hyprland: Option<HyprlandFragment>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) wallpaper: Option<WallpaperFragment>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) portal: Option<PortalFragment>,
    #[serde(default, skip_serializing_if = "ThemeWire::is_default")]
    pub(super) follow: FollowConfig,
    #[serde(flatten, skip_serializing)]
    pub(super) extra: BTreeMap<String, IgnoredAny>,
}

impl ThemeWire {
    fn is_default<T: Default + PartialEq>(value: &T) -> bool {
        value == &T::default()
    }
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
