use std::collections::HashSet;

use super::EventKind;
use super::ThemeEvent;

/// Server-side filter for `themeEvents`: which event kinds pass.
/// `LAGGED` notifications always pass - a lag must reach the
/// subscriber regardless of the requested kinds.
pub struct EventFilter {
    /// Requested kinds; `None` accepts every kind.
    kinds: Option<HashSet<EventKind>>,
}

impl EventFilter {
    /// Builds the filter; an explicitly empty `kinds` is rejected by
    /// the resolver before this is constructed.
    pub fn new(kinds: Option<Vec<EventKind>>) -> Self {
        Self {
            kinds: kinds.map(|kinds| kinds.into_iter().collect()),
        }
    }

    /// Whether `event` passes the kind check.
    pub fn accepts(&self, event: &ThemeEvent) -> bool {
        if event.kind == EventKind::Lagged {
            return true;
        }
        self.kinds.as_ref().is_none_or(|kinds| kinds.contains(&event.kind))
    }
}
