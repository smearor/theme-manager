//! `Applied` - a confirmed mutation's result, mirroring the
//! schema's `Applied` type.

use serde::Serialize;
use theme_manager_model::ThemeSnapshot;

use crate::ThemeEvent;

/// A confirmed mutation's result: the event that confirmed it plus
/// the snapshot published right after - the client sees both the
/// cause and the settled state in one response.
///
/// `event` is `None` for commands that apply without emitting (e.g.
/// `clearTargetOverrides`) - their ack is the confirmation and the
/// snapshot carries the effect.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Applied {
    /// The event that confirmed the command, if it emitted one.
    pub event: Option<ThemeEvent>,
    /// The snapshot published after the command applied.
    pub snapshot: ThemeSnapshot,
}
