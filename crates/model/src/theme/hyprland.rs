use crate::EffectiveMode;
use crate::HyprlandSet;
use serde::Deserialize;
use serde::Serialize;
use std::collections::BTreeMap;

/// The `hyprland` fragment of a theme: keyword → value pairs batched
/// to `hyprland-ctld` (`general:col.active_border`, `decoration:*`,
/// `misc:*`), per effective mode like `StyleFragment` (§17.5.0).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HyprlandFragment {
    /// Keywords applied when the effective mode resolves dark.
    pub dark: HyprlandSet,
    /// Keywords for light; falls back to `dark` when absent.
    #[serde(default)]
    pub light: Option<HyprlandSet>,
}

impl HyprlandFragment {
    /// Selects the keyword map for the resolved mode (light falls
    /// back to dark).
    pub fn for_mode(&self, mode: EffectiveMode) -> &BTreeMap<String, String> {
        match mode {
            EffectiveMode::Dark => &self.dark.keywords,
            EffectiveMode::Light => &self.light.as_ref().unwrap_or(&self.dark).keywords,
        }
    }
}
