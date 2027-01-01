use crate::EffectiveMode;
use crate::PlannedApply;
use crate::ThemeName;
use serde::Deserialize;
use serde::Serialize;

/// The deterministic rollout plan the engine builds from a theme:
/// one step per provider fragment, effective mode resolved (§8.1).
/// The runtime executes it via `ProviderRegistry::apply_all`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::SimpleObject))]
pub struct ApplyPlan {
    /// The theme this plan rolls out.
    pub theme: ThemeName,
    /// The resolved dark/light choice of this apply.
    pub effective_mode: EffectiveMode,
    /// One step per fragment, in provider order.
    pub steps: Vec<PlannedApply>,
}
