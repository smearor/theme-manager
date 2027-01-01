use crate::ProviderName;
use crate::ResolvedFragment;
use serde::Deserialize;
use serde::Serialize;

/// One step of an [`ApplyPlan`](crate::ApplyPlan): the provider to run
/// plus its resolved payload (§8.1).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::SimpleObject))]
#[cfg_attr(feature = "async-graphql", graphql(complex))]
pub struct PlannedApply {
    /// The provider channel this step belongs to.
    pub provider: ProviderName,
    /// The resolved fragment to push.
    #[cfg_attr(feature = "async-graphql", graphql(skip))]
    pub payload: ResolvedFragment,
}

/// The payload crosses the wire in its serde shape - a tagged
/// `{kind, value}` JSON object - because the resolved fragment's own
/// GraphQL projection would need derives on four fragment types.
#[cfg(feature = "async-graphql")]
#[async_graphql::ComplexObject]
impl PlannedApply {
    /// The resolved fragment payload in its serde shape
    /// (`{kind: "style" | "hyprland" | ..., value: ...}`).
    async fn payload(&self) -> async_graphql::Json<ResolvedFragment> {
        async_graphql::Json(self.payload.clone())
    }
}
