use theme_manager_model::ThemeSnapshot;
use theme_manager_runtime::Confirmed;

use super::ThemeEvent;

/// A confirmed mutation's result: the event that confirmed it plus
/// the snapshot published right after - the client sees both the
/// cause and the settled state in one response.
///
/// `event` is `null` for commands that apply without emitting (e.g.
/// `clearTargetOverrides`) - their ack is the confirmation and the
/// snapshot carries the effect.
#[derive(async_graphql::SimpleObject, Debug, Clone)]
pub struct Applied {
    /// The event that confirmed the command, if it emitted one.
    pub event: Option<ThemeEvent>,
    /// The snapshot published after the command applied.
    pub snapshot: ThemeSnapshot,
}

impl From<Confirmed> for Applied {
    fn from(confirmed: Confirmed) -> Self {
        Self {
            event: confirmed.event.as_ref().map(ThemeEvent::from),
            snapshot: confirmed.snapshot,
        }
    }
}
