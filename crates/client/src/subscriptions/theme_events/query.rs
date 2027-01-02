//! `ThemeEventsFilter` - the variables for `themeEvents`.

use crate::EventKind;
use cynic::QueryVariables;

/// Filter for the `themeEvents` subscription - mirrors the schema
/// argument; an explicitly empty `kinds` list is rejected by the
/// server (use `None` for all kinds).
#[derive(Debug, Default, Clone, QueryVariables)]
#[cynic(schema_module = "theme_manager_model::schema")]
pub struct ThemeEventsFilter {
    /// Event kinds to receive - `None` means all kinds.
    pub kinds: Option<Vec<EventKind>>,
}

impl ThemeEventsFilter {
    /// Every kind, unfiltered - the "give me everything"
    /// subscription.
    pub fn all() -> Self {
        Self::default()
    }

    /// Only the given kinds.
    pub fn kinds(kinds: impl Into<Vec<EventKind>>) -> Self {
        Self { kinds: Some(kinds.into()) }
    }
}
