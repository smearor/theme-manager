use crate::ApplyPlan;
use crate::DomainEvent;
use serde::Deserialize;
use serde::Serialize;

/// `ApplyTheme` stage 1's product (§2.3): the apply that has begun -
/// snapshot flipped, theme marked current - but whose provider
/// execution is still pending. The runtime publishes `event` first,
/// then runs `plan` through the `ProviderRegistry`.
///
/// Not to be confused with [`PlannedApply`](crate::PlannedApply) -
/// that is one step *inside* this plan.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PendingApply {
    /// The rollout plan handed to `ProviderRegistry::apply_all`.
    pub plan: ApplyPlan,
    /// The `ThemeChanged` announcement - published before provider
    /// execution starts.
    pub event: DomainEvent,
}
