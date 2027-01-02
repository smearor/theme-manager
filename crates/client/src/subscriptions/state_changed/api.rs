//! `state_change_stream()`/`state_changes()` methods of
//! [`ThemeManagerClient`].

use cynic::StreamingOperation;
use futures::StreamExt;
use futures_lite::Stream;

use theme_manager_model::ThemeSnapshot;

use crate::ClientError;
use crate::ThemeManagerClient;
use crate::subscriptions::state_changed::sub::StateChangedSub;
use crate::wire::ThemeSnapshotWire;
use crate::ws::subscribe;
use crate::ws::subscribe_reconnecting;

impl ThemeManagerClient {
    /// Snapshot stream (`stateChanged` subscription) - a single
    /// WebSocket connection; transport failures end the stream. For
    /// a stream that reconnects with backoff use
    /// [`ThemeManagerClient::state_changes`].
    pub async fn state_change_stream(&self) -> Result<impl Stream<Item = Result<ThemeSnapshot, ClientError>> + Send + 'static, ClientError> {
        let operation = StreamingOperation::<StateChangedSub, _>::subscription(());
        let payload = serde_json::to_value(operation).map_err(ClientError::Decode)?;
        let stream = subscribe::<ThemeSnapshotWire>(&self.endpoint, self.token.as_ref(), "stateChanged", payload).await?;
        Ok(stream.map(|item| item.map(ThemeSnapshot::from)))
    }

    /// Snapshot stream that survives transport failures - on a
    /// dropped connection it reconnects with exponential backoff
    /// (250 ms doubling up to 5 s) and resumes the subscription.
    /// Snapshots published during the gap are not recovered - the
    /// first item after a reconnect carries the then-current state.
    pub async fn state_changes(&self) -> Result<impl Stream<Item = Result<ThemeSnapshot, ClientError>> + Send + 'static, ClientError> {
        let operation = StreamingOperation::<StateChangedSub, _>::subscription(());
        let payload = serde_json::to_value(operation).map_err(ClientError::Decode)?;
        let initial = subscribe::<ThemeSnapshotWire>(&self.endpoint, self.token.as_ref(), "stateChanged", payload.clone()).await?;
        let reconnecting = subscribe_reconnecting::<ThemeSnapshotWire>(self.endpoint.clone(), self.token.clone(), "stateChanged", payload, initial);
        Ok(reconnecting.map(|item| item.map(ThemeSnapshot::from)))
    }
}
