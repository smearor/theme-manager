use async_graphql::Context;
use async_graphql::Result;
use async_graphql::Subscription;
use futures_util::Stream;
use theme_manager_model::ThemeSnapshot;
use theme_manager_runtime::ThemeManagerHandle;
use tokio_stream::StreamExt;
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::wrappers::WatchStream;
use tokio_stream::wrappers::errors::BroadcastStreamRecvError;

use crate::GraphqlError;
use crate::api::EventFilter;
use crate::api::EventKind;
use crate::api::ThemeEvent;

/// Live theme-state streams.
///
/// Streams are deltas only - a client needing initial state runs the
/// `snapshot` query first, then subscribes. Broadcast lag surfaces as a
/// synthetic `LAGGED` event carrying `skipped`, never a silent gap.
pub struct SubscriptionRoot;

impl SubscriptionRoot {
    /// Maps the domain-event broadcast into the wire event type,
    /// translating lag into a `LAGGED` notification and applying the
    /// kind filter.
    fn events(handle: &ThemeManagerHandle, filter: EventFilter) -> impl Stream<Item = ThemeEvent> {
        BroadcastStream::new(handle.subscribe())
            .filter_map(|result| match result {
                Ok(event) => Some(ThemeEvent::from(&event)),
                Err(BroadcastStreamRecvError::Lagged(skipped)) => Some(ThemeEvent::lagged(skipped)),
            })
            .filter(move |event| filter.accepts(event))
    }
}

#[Subscription]
impl SubscriptionRoot {
    /// Domain events of the theme manager. `kinds` narrows to specific
    /// `EventKind`s (omitted = all kinds, empty list rejected); `LAGGED`
    /// always passes the filter.
    async fn theme_events(&self, ctx: &Context<'_>, kinds: Option<Vec<EventKind>>) -> Result<impl Stream<Item = ThemeEvent>> {
        if kinds.as_ref().is_some_and(Vec::is_empty) {
            return Err(GraphqlError::EmptyKindsFilter.into_error());
        }
        let handle = ctx.data::<ThemeManagerHandle>()?;
        Ok(Self::events(handle, EventFilter::new(kinds)))
    }

    /// The snapshot after every state change - publishes whenever the
    /// runtime flips the watch channel.
    async fn state_changed(&self, ctx: &Context<'_>) -> Result<impl Stream<Item = ThemeSnapshot>> {
        let handle = ctx.data::<ThemeManagerHandle>()?;
        Ok(WatchStream::new(handle.watch_snapshot()))
    }
}
