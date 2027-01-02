//! `CurrentQuery` - the cynic fragment for the `current` query.

use crate::wire::ThemeInfoFields;
use cynic::QueryFragment;

/// Root-field wrapper for the `current` query.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "QueryRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "theme_manager_model::schema"
)]
pub(crate) struct CurrentQuery {
    /// `current` field.
    current: Option<ThemeInfoFields>,
}

#[cfg(test)]
mod tests {
    use super::CurrentQuery;

    /// The cynic-derived document selects the `current` field.
    #[test]
    fn current_document() {
        let query = cynic::Operation::<CurrentQuery>::query(()).query.to_string();
        for field in ["current", "name", "followEnabled"] {
            assert!(query.contains(field), "missing {field} in: {query}");
        }
    }
}
