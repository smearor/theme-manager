use crate::ProviderReport;
use crate::ThemeName;
use serde::Deserialize;
use serde::Serialize;
use std::time::Instant;

/// The aggregated result of a full theme rollout (§8.4).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::SimpleObject))]
pub struct ApplyReport {
    /// The theme that was applied.
    pub theme: ThemeName,
    /// One report per executed/skipped provider step.
    pub reports: Vec<ProviderReport>,
    /// When the rollout finished - engine-injected for determinism.
    /// Session-local `Instant` has no epoch and is not serialized.
    #[serde(skip, default = "Instant::now")]
    #[cfg_attr(feature = "async-graphql", graphql(skip))]
    pub applied_at: Instant,
}
