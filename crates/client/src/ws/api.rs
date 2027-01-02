//! `subscribe()` / `subscribe_reconnecting()` - connect and run a
//! `graphql-transport-ws` subscription through `graphql-ws-client`,
//! optionally reconnecting with backoff after transport drops.

use crate::ClientError;
use crate::ClientToken;
use crate::Endpoint;
use crate::ws::connection::TungsteniteConnection;
use crate::ws::operation::FieldOperation;
use crate::ws::stream::SubscriptionStream;
use futures::StreamExt;
use futures::stream::BoxStream;
use futures_lite::stream::Stream;
use serde::de::DeserializeOwned;
use serde_json::Value;
use serde_json::json;
use std::time::Duration;
use tokio::time::sleep;

/// First retry delay after a dropped connection.
const RECONNECT_DELAY_MIN: Duration = Duration::from_millis(250);
/// Retry delay cap - doubled per failed attempt until it lands here.
const RECONNECT_DELAY_MAX: Duration = Duration::from_secs(5);

/// Connects and sends `payload` as a `subscribe` operation, then
/// yields decoded `T`s until `complete`/`error` or transport end.
/// When `token` is set it rides in the `connection_init` payload as
/// `authToken` (the daemon's WS auth).
///
/// The connection actor runs on the tokio runtime so socket I/O does
/// not depend on consumer polling; the call resolves once the
/// `subscribe` frame has been written to the socket - a caller that
/// applies a theme right after wins the registration race against
/// `graphql-ws-client`'s lazy send (which would otherwise lose the
/// first events). `graphql-transport-ws` has no per-operation ack,
/// so server-side parsing still trails by a scheduling tick.
pub(crate) async fn subscribe<T>(
    endpoint: &Endpoint,
    token: Option<&ClientToken>,
    field: &'static str,
    payload: Value,
) -> Result<SubscriptionStream<T>, ClientError>
where
    T: DeserializeOwned + Send + 'static,
{
    let (connection, subscribe_sent) = TungsteniteConnection::connect(endpoint).await?;
    let mut builder = graphql_ws_client::Client::build(connection);
    if let Some(token) = token {
        builder = builder.payload(json!({ "authToken": token.as_str() }))?;
    }
    let (client, actor) = builder.await?;
    let actor_task = tokio::spawn(actor.into_future());
    let subscription = match client.subscribe(FieldOperation::<T>::new(payload, field)).await {
        Ok(subscription) => subscription,
        Err(error) => {
            actor_task.abort();
            return Err(error.into());
        }
    };
    if subscribe_sent.await.is_err() {
        actor_task.abort();
        return Err(ClientError::Protocol("connection closed before the subscribe frame was sent".into()));
    }
    let decoded = subscription.map(|item| item.map_err(ClientError::from));
    Ok(SubscriptionStream::new(Box::pin(decoded), actor_task))
}

/// Wraps `initial` (an established subscription) and reconnects with
/// exponential backoff once it ends or errors out - items lost during
/// a gap are not recovered, so callers re-read `snapshot()` after a
/// drop.
pub(crate) fn subscribe_reconnecting<T>(
    endpoint: Endpoint,
    token: Option<ClientToken>,
    field: &'static str,
    payload: Value,
    initial: impl Stream<Item = Result<T, ClientError>> + Send + 'static,
) -> impl Stream<Item = Result<T, ClientError>> + Send + 'static
where
    T: DeserializeOwned + Send + 'static,
{
    /// Connection state of the unfold-driven reconnect loop.
    enum State<T> {
        /// Currently streaming items.
        Active(BoxStream<'static, Result<T, ClientError>>),
        /// Sleeping out a backoff delay, then reconnecting.
        Backoff(Duration),
    }

    futures::stream::unfold(State::Active(Box::pin(initial) as BoxStream<_>), move |mut state| {
        let endpoint = endpoint.clone();
        let token = token.clone();
        let payload = payload.clone();
        async move {
            loop {
                match state {
                    State::Active(mut stream) => match stream.next().await {
                        Some(item) => return Some((item, State::Active(stream))),
                        None => state = State::Backoff(RECONNECT_DELAY_MIN),
                    },
                    State::Backoff(delay) => {
                        sleep(delay).await;
                        match subscribe(&endpoint, token.as_ref(), field, payload.clone()).await {
                            Ok(stream) => state = State::Active(Box::pin(stream) as BoxStream<_>),
                            Err(error) => return Some((Err(error), State::Backoff((delay * 2).min(RECONNECT_DELAY_MAX)))),
                        }
                    }
                }
            }
        }
    })
}
