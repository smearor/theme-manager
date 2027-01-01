use crate::ModelError;
use crate::ProviderName;
use crate::Validation;
use serde::Deserialize;
use serde::Serialize;
use smearor_theme_model::ColorScheme;

/// The `portal` fragment: a global `org.freedesktop.appearance`
/// `color-scheme` write (reaches Flatpak/Qt, GTK3 indirectly).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PortalFragment {
    /// The scheme to publish on the portal.
    pub color_scheme: Option<ColorScheme>,
}

/// A `[themes.portal]` table without `color_scheme` would emit an
/// apply step writing nothing - rejected at load.
impl Validation for PortalFragment {
    type Context = str;

    fn validate(&self, owner: &str) -> Result<(), ModelError> {
        if self.color_scheme.is_none() {
            return Err(ModelError::VacuousProviderFragment {
                owner: owner.to_string(),
                provider: ProviderName::portal(),
            });
        }
        Ok(())
    }
}
