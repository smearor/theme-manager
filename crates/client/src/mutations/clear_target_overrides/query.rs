//! `ClearTargetOverridesMutation`/`ClearTargetOverridesArgs` - the
//! cynic fragment and variables for `clearTargetOverrides`.

use crate::wire::AppliedFields;
use cynic::QueryFragment;
use cynic::QueryVariables;
use theme_manager_model::Label;

/// Variables of the `clearTargetOverrides` mutation.
#[derive(Debug, QueryVariables)]
#[cynic(schema_module = "theme_manager_model::schema")]
pub(crate) struct ClearTargetOverridesArgs {
    /// The style target's label.
    pub target: Label,
}

/// Root-field wrapper for the `clearTargetOverrides` mutation.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "MutationRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "theme_manager_model::schema",
    variables = "ClearTargetOverridesArgs"
)]
pub(crate) struct ClearTargetOverridesMutation {
    /// `clearTargetOverrides` field.
    #[arguments(target: $target)]
    clear_target_overrides: AppliedFields,
}

#[cfg(test)]
mod tests {
    use super::ClearTargetOverridesArgs;
    use super::ClearTargetOverridesMutation;
    use theme_manager_model::Label;

    /// The cynic-derived document passes `target` and selects
    /// `Applied`.
    #[test]
    fn clear_target_overrides_document() {
        let query = cynic::Operation::<ClearTargetOverridesMutation, _>::mutation(ClearTargetOverridesArgs {
            target: Label::new("swipe-launcher").expect("valid label"),
        })
        .query
        .to_string();
        for field in ["$target: Label!", "clearTargetOverrides", "snapshot"] {
            assert!(query.contains(field), "missing {field} in: {query}");
        }
    }
}
