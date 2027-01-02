//! `ThemeEventsSub` - the cynic fragment for the `themeEvents`
//! subscription.

use crate::subscriptions::theme_events::query::ThemeEventsFilterFields;
use crate::wire::ThemeEventFields;
use cynic::QueryFragment;

/// Root-field wrapper for the `themeEvents` subscription.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "SubscriptionRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "theme_manager_model::schema",
    variables = "ThemeEventsFilter"
)]
pub(crate) struct ThemeEventsSub {
    /// `themeEvents` field.
    #[arguments(kinds: $kinds)]
    theme_events: ThemeEventFields,
}

#[cfg(test)]
mod tests {
    use super::ThemeEventsSub;
    use crate::ThemeEventsFilter;
    use cynic::StreamingOperation;

    /// The cynic-derived document declares `kinds` and selects the
    /// flattened `ThemeEvent` payload fields.
    #[test]
    fn theme_events_document() {
        let query = StreamingOperation::<ThemeEventsSub, _>::subscription(ThemeEventsFilter::all())
            .query()
            .to_string();
        for field in ["$kinds: [EventKind!]", "themeEvents", "kind", "skipped", "report", "plan"] {
            assert!(query.contains(field), "missing {field} in: {query}");
        }
    }
}
