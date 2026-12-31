use crate::ProviderName;
use crate::ResolvedFragment;
use serde::Deserialize;
use serde::Serialize;

/// One step of an [`ApplyPlan`](crate::ApplyPlan): the provider to run
/// plus its resolved payload (§8.1).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlannedApply {
    /// The provider channel this step belongs to.
    pub provider: ProviderName,
    /// The resolved fragment to push.
    pub payload: ResolvedFragment,
}
