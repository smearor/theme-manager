//! Wire projections on top of `theme-manager-model`: the flattened
//! `DomainEvent` shape, the subscription filter, the `Applied`
//! mutation result and the dispatch helper that turns
//! `send_confirmed` outcomes into `Applied`s or [`GraphqlError`]s.

mod applied;
mod dispatch;
mod event_filter;
mod event_kind;
mod theme_event;

pub use applied::Applied;
pub use dispatch::dispatch;
pub use event_filter::EventFilter;
pub use event_kind::EventKind;
pub use smearor_commons_daemon::InterfaceAuth;
pub use theme_event::ThemeEvent;
