//! `SetThemeMutation` - the cynic fragment for `setTheme`.

use crate::queries::theme::query::ThemeArgsFields;
use crate::wire::AppliedFields;
use cynic::QueryFragment;

/// Root-field wrapper for the `setTheme` mutation.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "MutationRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "theme_manager_model::schema",
    variables = "ThemeArgs"
)]
pub(crate) struct SetThemeMutation {
    /// `setTheme` field.
    #[arguments(name: $name)]
    set_theme: AppliedFields,
}

#[cfg(test)]
mod tests {
    use super::SetThemeMutation;
    use crate::queries::theme::query::ThemeArgs;
    use theme_manager_model::ThemeName;

    /// The cynic-derived document passes `name` and selects the
    /// `Applied` payload.
    #[test]
    fn set_theme_document() {
        let query = cynic::Operation::<SetThemeMutation, _>::mutation(ThemeArgs {
            name: ThemeName::new("gruvbox").expect("valid theme name"),
        })
        .query
        .to_string();
        for field in ["$name: ThemeName!", "setTheme", "event", "snapshot"] {
            assert!(query.contains(field), "missing {field} in: {query}");
        }
    }
}
