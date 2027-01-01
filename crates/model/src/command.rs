use crate::Label;
use crate::PaletteHint;
use crate::StyleMode;
use crate::ThemeName;
use crate::WallpaperId;
use serde::Deserialize;
use serde::Serialize;
use smearor_theme_model::ColorScheme;
use smearor_theme_model::StyleProperty;

/// Every mutation the engine accepts (§8.5).
///
/// The `WallpaperChanged`/`PortalColorSchemeChanged`/
/// `TargetStyleObserved` variants are adapter inputs - runtime
/// source tasks translate external events into the same command
/// channel clients use.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ThemeCommand {
    /// Rolls the theme out over all providers.
    ApplyTheme {
        /// The theme to apply.
        name: ThemeName,
    },
    /// Computes the `ApplyPlan` without applying it.
    PreviewTheme {
        /// The theme to preview.
        name: ThemeName,
    },
    /// Sets the `StyleMode` of one target.
    SetTargetMode {
        /// The PM label of the target.
        target: Label,
        /// The participation mode.
        mode: StyleMode,
    },
    /// Switches the follow pipeline globally.
    SetFollowEnabled {
        /// `true` enables wallpaper-hint processing.
        enabled: bool,
    },
    /// Reloads `config.toml` + `themes.toml`.
    Reload,
    /// Clears the named-color overrides of one target.
    ClearTargetOverrides {
        /// The PM label of the target.
        target: Label,
    },
    /// Internal adapter input: the active wallpaper changed
    /// (FollowSource, Phase 6; the hint arrives already resolved).
    WallpaperChanged {
        /// The newly active item.
        item: WallpaperId,
        /// Its effective `palette_hint` (item > playlist > scene).
        hint: Option<PaletteHint>,
    },
    /// Internal adapter input: the portal color-scheme flipped
    /// (PortalSource, Phase 8).
    PortalColorSchemeChanged {
        /// The new system scheme.
        scheme: ColorScheme,
    },
    /// Internal adapter input: a manual `Style1` write was observed
    /// on a target process (`ProcessStyleChanged`, Phase 8).
    TargetStyleObserved {
        /// The PM label of the target.
        label: Label,
        /// The property written - name and typed value; adapters map
        /// `(dbus_name, wire_value)` pairs via `StyleProperty::from_wire`.
        property: StyleProperty,
    },
}
