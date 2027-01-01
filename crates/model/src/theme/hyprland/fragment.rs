use crate::DualMode;
use crate::HyprlandSet;

/// The `hyprland` fragment of a theme: a [`DualMode`] of keyword sets
/// batched to `hyprland-ctld` (`general:col.active_border`,
/// `decoration:*`, `misc:*`) per effective mode (§17.5.0).
pub type HyprlandFragment = DualMode<HyprlandSet>;
