use crate::HyprlandSet;
use crate::PortalFragment;
use crate::StyleSet;
use crate::WallpaperFragment;
use serde::Deserialize;
use serde::Serialize;

/// The mode-resolved payload of a [`PlannedApply`](crate::PlannedApply)
/// step - the planner has already selected dark vs. light and merged
/// fallbacks, so providers get exactly what to push.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind", content = "value")]
pub enum ResolvedFragment {
    /// Resolved style set for the `io.smearor.Style1` channel.
    Style(StyleSet),
    /// Resolved keyword set for `hyprland-ctld`.
    Hyprland(HyprlandSet),
    /// The `wallpaperd` reference to activate.
    Wallpaper(WallpaperFragment),
    /// The portal `color-scheme` write.
    Portal(PortalFragment),
}
