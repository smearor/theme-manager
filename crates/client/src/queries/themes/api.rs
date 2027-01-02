//! `themes()` method of [`ThemeManagerClient`].

use theme_manager_model::ThemeInfo;

use crate::ClientError;
use crate::ThemeManagerClient;
use crate::queries::themes::query::ThemesQuery;
use crate::wire::ThemeInfoWire;

impl ThemeManagerClient {
    /// All configured themes as display projections (`themes` query).
    pub async fn list_themes(&self) -> Result<Vec<ThemeInfo>, ClientError> {
        let wires: Vec<ThemeInfoWire> = self.call_query::<ThemesQuery, _, _>("themes", ()).await?;
        Ok(wires.into_iter().map(ThemeInfo::from).collect())
    }
}
