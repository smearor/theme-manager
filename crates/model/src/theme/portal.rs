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
