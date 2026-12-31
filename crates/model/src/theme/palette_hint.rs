use crate::NamedColors;
use serde::Deserialize;
use serde::Serialize;
use smearor_theme_model::ColorScheme;
use std::collections::BTreeMap;

/// A wallpaper-declared mood, consumed by `follow` targets
/// (Phase 6). Domain mirror of `wallpaper-engine-model`'s
/// `PaletteHint` - the client maps between the two wire forms.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PaletteHint {
    /// Preferred scheme for follow targets (`None` = unchanged).
    pub scheme: Option<ColorScheme>,
    /// Named colors derived from the wallpaper.
    pub named_colors: NamedColors,
    /// Optional Hyprland keyword derivations (opaque strings).
    pub hyprland: BTreeMap<String, String>,
}
