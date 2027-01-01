use crate::EffectiveMode;
use crate::ModelError;
use crate::Validation;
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

/// A mode-resolved pair validates `dark` and - when present -
/// `light`; the shared traversal of mode-sensitive fragments lives
/// here, once.
impl<T: Validation<Context = str>> Validation for DualMode<T> {
    type Context = str;

    fn validate(&self, owner: &str) -> Result<(), ModelError> {
        self.dark.validate(owner)?;
        if let Some(light) = &self.light {
            light.validate(owner)?;
        }
        Ok(())
    }
}
