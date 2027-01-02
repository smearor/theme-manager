//! `StateChangedSub` - the cynic fragment for the `stateChanged`
//! subscription.

use crate::wire::ThemeSnapshotFields;
use cynic::QueryFragment;

/// Root-field wrapper for the `stateChanged` subscription.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "SubscriptionRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "theme_manager_model::schema"
)]
pub(crate) struct StateChangedSub {
    /// `stateChanged` field.
    state_changed: ThemeSnapshotFields,
}

#[cfg(test)]
mod tests {
    use super::StateChangedSub;
    use cynic::StreamingOperation;

    /// The cynic-derived document selects the `ThemeSnapshot`
    /// payload.
    #[test]
    fn state_changed_document() {
        let query = StreamingOperation::<StateChangedSub, _>::subscription(()).query().to_string();
        for field in ["stateChanged", "currentTheme", "effectiveMode", "targets"] {
            assert!(query.contains(field), "missing {field} in: {query}");
        }
    }
}
