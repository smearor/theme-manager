use crate::EffectiveMode;
use serde::Deserialize;
use serde::Serialize;

/// A pair of mode-resolved values: `dark` plus an optional `light`
/// that falls back to `dark` when absent.
///
/// The shared wire shape of mode-sensitive fragments
/// (`StyleFragment`, `HyprlandFragment`) - the fallback rule lives
/// exactly once, here.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DualMode<T> {
    /// The value applied when the effective mode resolves dark.
    pub dark: T,
    /// The light value; light consumers fall back to `dark` when absent.
    #[serde(default)]
    pub light: Option<T>,
}

impl<T> DualMode<T> {
    /// Selects the value for the resolved mode (light falls back to dark).
    pub fn for_mode(&self, mode: EffectiveMode) -> &T {
        match mode {
            EffectiveMode::Dark => &self.dark,
            EffectiveMode::Light => self.light.as_ref().unwrap_or(&self.dark),
        }
    }
}
