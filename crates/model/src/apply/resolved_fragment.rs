use crate::PortalFragment;
use crate::StyleSet;
use crate::WallpaperRef;
use serde::Deserialize;
use serde::Serialize;
use std::collections::BTreeMap;

/// The mode-resolved payload of a [`PlannedApply`](crate::PlannedApply)
/// step - the planner has already selected dark vs. light and merged
/// fallbacks, so providers get exactly what to push.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind", content = "value")]
pub enum ResolvedFragment {
    /// Resolved style set for the `io.smearor.Style1` channel.
    Style(StyleSet),
    /// Resolved keyword map for `hyprland-ctld`.
    Hyprland(BTreeMap<String, String>),
    /// The `wallpaperd` reference to activate.
    Wallpaper(WallpaperRef),
    /// The portal `color-scheme` write.
    Portal(PortalFragment),
}
