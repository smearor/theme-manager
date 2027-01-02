//! `theme_event_stream()`/`theme_events()` methods of
//! [`ThemeManagerClient`].

use cynic::StreamingOperation;
use futures::StreamExt;
use futures_lite::Stream;

use crate::ClientError;
use crate::ThemeEvent;
use crate::ThemeManagerClient;
use crate::subscriptions::theme_events::ThemeEventsFilter;
use crate::subscriptions::theme_events::sub::ThemeEventsSub;
use crate::wire::ThemeEventWire;
use crate::ws::subscribe;
use crate::ws::subscribe_reconnecting;

impl ThemeManagerClient {
    /// Filtered domain-event stream (`themeEvents` subscription) -
    /// a single WebSocket connection; transport failures end the
    /// stream. For a stream that reconnects with backoff use
    /// [`ThemeManagerClient::theme_events`].
    pub async fn subscribe_events_stream(
        &self,
        filter: &ThemeEventsFilter,
    ) -> Result<impl Stream<Item = Result<ThemeEvent, ClientError>> + Send + 'static, ClientError> {
        let operation = StreamingOperation::<ThemeEventsSub, _>::subscription(filter.clone());
        let payload = serde_json::to_value(operation).map_err(ClientError::Decode)?;
        let stream = subscribe::<ThemeEventWire>(&self.endpoint, self.token.as_ref(), "themeEvents", payload).await?;
        Ok(stream.map(|item| item.and_then(|wire| wire.try_into())))
    }

    /// Domain-event stream that survives transport failures - on a
    /// dropped connection it reconnects with exponential backoff
    /// (250 ms doubling up to 5 s) and resumes the subscription.
    ///
    /// A gap between disconnect and reconnect loses events - after a
    /// reconnect, re-read [`ThemeManagerClient::snapshot`] to
    /// resynchronize (the stream does not synthesize a `LAGGED`
    /// item). The first connection failure surfaces as the returned
    /// `Err` - subsequent drops continue inside the stream.
    pub async fn subscribe_events(
        &self,
        filter: &ThemeEventsFilter,
    ) -> Result<impl Stream<Item = Result<ThemeEvent, ClientError>> + Send + 'static, ClientError> {
        let operation = StreamingOperation::<ThemeEventsSub, _>::subscription(filter.clone());
        let payload = serde_json::to_value(operation).map_err(ClientError::Decode)?;
        // Fail fast on an unreachable daemon or a rejected token -
        // only drops of an established connection are retried.
        let initial = subscribe::<ThemeEventWire>(&self.endpoint, self.token.as_ref(), "themeEvents", payload.clone()).await?;
        let reconnecting = subscribe_reconnecting::<ThemeEventWire>(self.endpoint.clone(), self.token.clone(), "themeEvents", payload, initial);
        Ok(reconnecting.map(|item| item.and_then(|wire| wire.try_into())))
    }
}
