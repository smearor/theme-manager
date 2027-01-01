use crate::ModelError;
use crate::ProviderName;
use crate::Validation;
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

/// An empty `keywords` map would produce an apply step that pushes
/// nothing - an authoring error rejected at load. Keyword values
/// stay opaque Hyprland syntax and are not parsed (§17.1.3).
impl Validation for HyprlandSet {
    type Context = str;

    fn validate(&self, owner: &str) -> Result<(), ModelError> {
        if self.keywords.is_empty() {
            return Err(ModelError::VacuousProviderFragment {
                owner: owner.to_string(),
                provider: ProviderName::hyprland(),
            });
        }
        Ok(())
    }
}
