//! `ThemesQuery` - the cynic fragment for the `themes` query.

use crate::wire::ThemeInfoFields;
use cynic::QueryFragment;

/// Root-field wrapper for the `themes` query - cynic derives the
/// document and checks every selected field against `schema.graphql`
/// at compile time. The fields are selection markers only - the
/// response decodes through the wire types' `Deserialize`.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "QueryRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "theme_manager_model::schema"
)]
pub(crate) struct ThemesQuery {
    /// `themes` field.
    themes: Vec<ThemeInfoFields>,
}

#[cfg(test)]
mod tests {
    use super::ThemesQuery;

    /// The cynic-derived document selects the `ThemeInfo` wire
    /// fields.
    #[test]
    fn themes_document() {
        let query = cynic::Operation::<ThemesQuery>::query(()).query.to_string();
        for field in ["themes", "name", "description", "mode", "previewIcon", "providers", "followEnabled"] {
            assert!(query.contains(field), "missing {field} in: {query}");
        }
    }
}
