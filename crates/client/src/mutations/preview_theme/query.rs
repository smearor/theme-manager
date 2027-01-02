//! `PreviewThemeMutation` - the cynic fragment for `previewTheme`.

use crate::queries::theme::query::ThemeArgsFields;
use crate::wire::ApplyPlanFields;
use cynic::QueryFragment;

/// Root-field wrapper for the `previewTheme` mutation.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "MutationRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "theme_manager_model::schema",
    variables = "ThemeArgs"
)]
pub(crate) struct PreviewThemeMutation {
    /// `previewTheme` field.
    #[arguments(name: $name)]
    preview_theme: ApplyPlanFields,
}

#[cfg(test)]
mod tests {
    use super::PreviewThemeMutation;
    use crate::queries::theme::query::ThemeArgs;
    use theme_manager_model::ThemeName;

    /// The cynic-derived document passes `name` and selects the
    /// `ApplyPlan` payload.
    #[test]
    fn preview_theme_document() {
        let query = cynic::Operation::<PreviewThemeMutation, _>::mutation(ThemeArgs {
            name: ThemeName::new("gruvbox").expect("valid theme name"),
        })
        .query
        .to_string();
        for field in ["$name: ThemeName!", "previewTheme", "effectiveMode", "steps", "provider", "payload"] {
            assert!(query.contains(field), "missing {field} in: {query}");
        }
    }
}
