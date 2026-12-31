use crate::EffectiveMode;
use crate::StyleSet;
use serde::Deserialize;
use serde::Serialize;

/// The `style` fragment of a theme: dark set plus optional light set.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StyleFragment {
    /// The set applied when the effective mode resolves dark.
    pub dark: StyleSet,
    /// The light set; light consumers fall back to `dark` when absent.
    #[serde(default)]
    pub light: Option<StyleSet>,
}

impl StyleFragment {
    /// Selects the set for the resolved mode (light falls back to dark).
    pub fn for_mode(&self, mode: EffectiveMode) -> &StyleSet {
        match mode {
            EffectiveMode::Dark => &self.dark,
            EffectiveMode::Light => self.light.as_ref().unwrap_or(&self.dark),
        }
    }
}
