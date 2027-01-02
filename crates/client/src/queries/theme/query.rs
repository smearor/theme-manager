//! `ThemeQuery`/`ThemeArgs` - the cynic fragment and variables for
//! the `theme` query.

use crate::wire::ThemeInfoFields;
use cynic::QueryFragment;
use cynic::QueryVariables;
use theme_manager_model::ThemeName;

/// Variables of the `theme` query.
#[derive(Debug, QueryVariables)]
#[cynic(schema_module = "theme_manager_model::schema")]
pub(crate) struct ThemeArgs {
    /// The theme name to look up.
    pub name: ThemeName,
}

/// Root-field wrapper for the `theme` query.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "QueryRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "theme_manager_model::schema",
    variables = "ThemeArgs"
)]
pub(crate) struct ThemeQuery {
    /// `theme` field.
    #[arguments(name: $name)]
    theme: Option<ThemeInfoFields>,
}

#[cfg(test)]
mod tests {
    use super::ThemeArgs;
    use super::ThemeQuery;
    use theme_manager_model::ThemeName;

    /// The cynic-derived document passes `name` and selects the
    /// `ThemeInfo` wire fields.
    #[test]
    fn theme_document() {
        let query = cynic::Operation::<ThemeQuery, _>::query(ThemeArgs {
            name: ThemeName::new("gruvbox").expect("valid theme name"),
        })
        .query
        .to_string();
        for field in ["$name: ThemeName!", "theme", "previewIcon", "followEnabled"] {
            assert!(query.contains(field), "missing {field} in: {query}");
        }
    }
}
