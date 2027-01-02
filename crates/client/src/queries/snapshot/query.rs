//! `SnapshotQuery` - the cynic fragment for the `snapshot` query.

use crate::wire::ThemeSnapshotFields;
use cynic::QueryFragment;

/// Root-field wrapper for the `snapshot` query.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "QueryRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "theme_manager_model::schema"
)]
pub(crate) struct SnapshotQuery {
    /// `snapshot` field.
    snapshot: ThemeSnapshotFields,
}

#[cfg(test)]
mod tests {
    use super::SnapshotQuery;

    /// The cynic-derived document selects the snapshot's sections.
    #[test]
    fn snapshot_document() {
        let query = cynic::Operation::<SnapshotQuery>::query(()).query.to_string();
        for field in ["snapshot", "themes", "currentTheme", "effectiveMode", "followEnabled", "targets", "lastApply"] {
            assert!(query.contains(field), "missing {field} in: {query}");
        }
    }
}
