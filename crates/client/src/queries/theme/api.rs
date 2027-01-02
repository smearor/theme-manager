//! `theme()` method of [`ThemeManagerClient`].

use theme_manager_model::ThemeInfo;
use theme_manager_model::ThemeName;

use crate::ClientError;
use crate::ThemeManagerClient;
use crate::queries::theme::query::ThemeArgs;
use crate::queries::theme::query::ThemeQuery;
use crate::wire::ThemeInfoWire;

impl ThemeManagerClient {
    /// One theme's display projection (`theme` query) - `None` when
    /// the name is not configured.
    pub async fn describe_theme(&self, name: ThemeName) -> Result<Option<ThemeInfo>, ClientError> {
        let wire: Option<ThemeInfoWire> = self.call_query::<ThemeQuery, _, _>("theme", ThemeArgs { name }).await?;
        Ok(wire.map(ThemeInfo::from))
    }
}
