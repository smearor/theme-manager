use crate::ProviderName;
use crate::Theme;
use crate::ThemeMode;
use crate::ThemeName;
use serde::Deserialize;
use serde::Serialize;

/// The display projection of a [`Theme`] for snapshots and clients
/// (`ListThemes` rows, picker lists).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::SimpleObject))]
pub struct ThemeInfo {
    /// Theme name.
    pub name: ThemeName,
    /// Description for pickers.
    pub description: String,
    /// Preferred mode.
    pub mode: ThemeMode,
    /// Icon name for previews.
    pub preview_icon: Option<String>,
    /// Preview image path - a display string so it can cross the
    /// GraphQL wire (`Theme` keeps the `PathBuf`).
    pub preview_image_path: Option<String>,
    /// Provider keys this theme has fragments for.
    pub providers: Vec<ProviderName>,
    /// Whether the theme opts into follow mode.
    pub follow_enabled: bool,
}

impl From<&Theme> for ThemeInfo {
    fn from(theme: &Theme) -> Self {
        ThemeInfo {
            name: theme.name.clone(),
            description: theme.description.clone(),
            mode: theme.mode,
            preview_icon: theme.preview_icon.clone(),
            preview_image_path: theme.preview_image_path.as_ref().map(|path| path.display().to_string()),
            providers: theme.providers(),
            follow_enabled: theme.follow.enabled,
        }
    }
}
