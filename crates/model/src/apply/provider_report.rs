use crate::ProviderName;
use crate::ProviderStatus;
use serde::Deserialize;
use serde::Serialize;

/// The result of one [`PlannedApply`](crate::PlannedApply) step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::SimpleObject))]
pub struct ProviderReport {
    /// The provider that ran (or skipped) the step.
    pub provider: ProviderName,
    /// The outcome.
    pub status: ProviderStatus,
    /// Human-readable detail (error text, applied object, skipped keys).
    pub detail: String,
}
