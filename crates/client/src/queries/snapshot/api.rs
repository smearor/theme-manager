//! `snapshot()` method of [`ThemeManagerClient`].

use theme_manager_model::ThemeSnapshot;

use crate::ClientError;
use crate::ThemeManagerClient;
use crate::queries::snapshot::query::SnapshotQuery;
use crate::wire::ThemeSnapshotWire;

impl ThemeManagerClient {
    /// The complete state projection: themes, current theme,
    /// effective mode, follow switch, target participation and the
    /// last rollout (`snapshot` query).
    pub async fn snapshot(&self) -> Result<ThemeSnapshot, ClientError> {
        let wire: ThemeSnapshotWire = self.call_query::<SnapshotQuery, _, _>("snapshot", ()).await?;
        Ok(wire.into())
    }
}
