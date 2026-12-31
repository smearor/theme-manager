use serde::Deserialize;
use serde::Serialize;
use std::collections::BTreeMap;

/// One mode-resolved Hyprland keyword set
/// (`[themes.hyprland.dark] keywords = { ... }`).
///
/// Values are opaque Hyprland syntax (`rgba(...)ee`, `0xAARRGGBB`,
/// `45deg` gradients) - the provider passes them to `hyprland-ctld`
/// unchanged.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HyprlandSet {
    /// Keyword → value pairs applied in one `ctl_batch` call.
    pub keywords: BTreeMap<String, String>,
}
