//! `ThemeInfoFields`/`ThemeInfoWire` - selection marker and decode
//! shape for the `ThemeInfo` object.

use cynic::QueryFragment;
use serde::Deserialize;
use theme_manager_model::ProviderName;
use theme_manager_model::ThemeInfo;
use theme_manager_model::ThemeName;

use crate::wire::ProviderNameWire;
use crate::wire::ThemeModeWire;

/// The `ThemeInfo` selection - cynic derives the document fields
/// from this marker.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "ThemeInfo",
    schema_path = "../graphql/schema.graphql",
    schema_module = "theme_manager_model::schema"
)]
pub(crate) struct ThemeInfoFields {
    /// `name` field.
    name: ThemeName,
    /// `description` field.
    description: String,
    /// `mode` field.
    mode: ThemeModeWire,
    /// `previewIcon` field.
    preview_icon: Option<String>,
    /// `previewImagePath` field.
    preview_image_path: Option<String>,
    /// `providers` field.
    providers: Vec<ProviderNameWire>,
    /// `followEnabled` field.
    follow_enabled: bool,
}

/// The `ThemeInfo` object in its wire (camelCase) shape.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ThemeInfoWire {
    /// Theme name.
    pub name: ThemeName,
    /// Description for pickers.
    pub description: String,
    /// Preferred mode.
    pub mode: ThemeModeWire,
    /// Icon name for previews.
    pub preview_icon: Option<String>,
    /// Preview image path.
    pub preview_image_path: Option<String>,
    /// Provider keys this theme has fragments for.
    pub providers: Vec<ProviderNameWire>,
    /// Whether the theme opts into follow mode.
    pub follow_enabled: bool,
}

impl From<ThemeInfoWire> for ThemeInfo {
    fn from(wire: ThemeInfoWire) -> Self {
        ThemeInfo {
            name: wire.name,
            description: wire.description,
            mode: wire.mode.into(),
            preview_icon: wire.preview_icon,
            // Server-side preview path - not exposed over the wire.
            preview_image_path: wire.preview_image_path,
            providers: wire.providers.into_iter().map(ProviderName::from).collect(),
            follow_enabled: wire.follow_enabled,
        }
    }
}
