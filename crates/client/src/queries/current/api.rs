//! `current()` method of [`ThemeManagerClient`].

use theme_manager_model::ThemeInfo;

use crate::ClientError;
use crate::ThemeManagerClient;
use crate::queries::current::query::CurrentQuery;
use crate::wire::ThemeInfoWire;

impl ThemeManagerClient {
    /// The currently applied theme's info (`current` query) -
    /// `None` when none has been applied yet.
    pub async fn current_theme(&self) -> Result<Option<ThemeInfo>, ClientError> {
        let wire: Option<ThemeInfoWire> = self.call_query::<CurrentQuery, _, _>("current", ()).await?;
        Ok(wire.map(ThemeInfo::from))
    }
}
