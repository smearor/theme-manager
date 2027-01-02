//! `SetTargetModeMutation`/`SetTargetModeArgs` - the cynic fragment
//! and variables for `setTargetMode`.

use crate::wire::AppliedFields;
use crate::wire::StyleModeWire;
use cynic::QueryFragment;
use cynic::QueryVariables;
use theme_manager_model::Label;

/// Variables of the `setTargetMode` mutation.
#[derive(Debug, QueryVariables)]
#[cynic(schema_module = "theme_manager_model::schema")]
pub(crate) struct SetTargetModeArgs {
    /// The style target's label.
    pub target: Label,
    /// The participation mode to set.
    pub mode: StyleModeWire,
}

/// Root-field wrapper for the `setTargetMode` mutation.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "MutationRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "theme_manager_model::schema",
    variables = "SetTargetModeArgs"
)]
pub(crate) struct SetTargetModeMutation {
    /// `setTargetMode` field.
    #[arguments(target: $target, mode: $mode)]
    set_target_mode: AppliedFields,
}

#[cfg(test)]
mod tests {
    use super::SetTargetModeArgs;
    use super::SetTargetModeMutation;
    use crate::wire::StyleModeWire;
    use theme_manager_model::Label;

    /// The cynic-derived document passes `target`/`mode` and
    /// selects `Applied`.
    #[test]
    fn set_target_mode_document() {
        let query = cynic::Operation::<SetTargetModeMutation, _>::mutation(SetTargetModeArgs {
            target: Label::new("swipe-launcher").expect("valid label"),
            mode: StyleModeWire::Remember,
        })
        .query
        .to_string();
        for field in ["$target: Label!", "$mode: StyleMode!", "setTargetMode", "snapshot"] {
            assert!(query.contains(field), "missing {field} in: {query}");
        }
    }
}
