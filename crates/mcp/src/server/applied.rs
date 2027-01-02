//! `Applied` - the serializable projection of a confirmed mutation
//! for tool output.

use serde::Serialize;
use theme_manager_model::DomainEvent;
use theme_manager_model::ThemeSnapshot;
use theme_manager_runtime::Confirmed;

/// A confirmed mutation's result for tool output: the event that
/// confirmed the command (if it emitted one) plus the settled
/// snapshot - the same projection the GraphQL `Applied` type
/// carries.
#[derive(Debug, Serialize)]
pub(crate) struct Applied {
    /// The event that confirmed the command, if it emitted one.
    pub event: Option<DomainEvent>,
    /// The snapshot published after the command applied.
    pub snapshot: ThemeSnapshot,
}

impl From<Confirmed> for Applied {
    fn from(confirmed: Confirmed) -> Self {
        Self {
            event: confirmed.event,
            snapshot: confirmed.snapshot,
        }
    }
}
