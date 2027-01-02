//! `SetFollowEnabledMutation`/`SetFollowEnabledArgs` - the cynic
//! fragment and variables for `setFollowEnabled`.

use crate::wire::AppliedFields;
use cynic::QueryFragment;
use cynic::QueryVariables;

/// Variables of the `setFollowEnabled` mutation.
#[derive(Debug, QueryVariables)]
#[cynic(schema_module = "theme_manager_model::schema")]
pub(crate) struct SetFollowEnabledArgs {
    /// The follow switch's new state.
    pub enabled: bool,
}

/// Root-field wrapper for the `setFollowEnabled` mutation.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "MutationRoot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "theme_manager_model::schema",
    variables = "SetFollowEnabledArgs"
)]
pub(crate) struct SetFollowEnabledMutation {
    /// `setFollowEnabled` field.
    #[arguments(enabled: $enabled)]
    set_follow_enabled: AppliedFields,
}

#[cfg(test)]
mod tests {
    use super::SetFollowEnabledArgs;
    use super::SetFollowEnabledMutation;

    /// The cynic-derived document passes `enabled` and selects
    /// `Applied`.
    #[test]
    fn set_follow_enabled_document() {
        let query = cynic::Operation::<SetFollowEnabledMutation, _>::mutation(SetFollowEnabledArgs { enabled: true })
            .query
            .to_string();
        for field in ["$enabled: Boolean!", "setFollowEnabled", "snapshot"] {
            assert!(query.contains(field), "missing {field} in: {query}");
        }
    }
}
