//! `ReloadMutation` - the cynic fragment for `reload`.

use crate::wire::AppliedFields;
use cynic::QueryFragment;

/// Root-field wrapper for the `reload` mutation.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "MutationRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "theme_manager_model::schema"
)]
pub(crate) struct ReloadMutation {
    /// `reload` field.
    reload: AppliedFields,
}

#[cfg(test)]
mod tests {
    use super::ReloadMutation;

    /// The cynic-derived document selects `reload` and `Applied`.
    #[test]
    fn reload_document() {
        let query = cynic::Operation::<ReloadMutation>::mutation(()).query.to_string();
        for field in ["reload", "event", "snapshot"] {
            assert!(query.contains(field), "missing {field} in: {query}");
        }
    }
}
