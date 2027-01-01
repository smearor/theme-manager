use serde::Deserialize;
use serde::Serialize;

/// The outcome class of one provider step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::Enum))]
pub enum ProviderStatus {
    /// The fragment was applied successfully.
    Applied,
    /// The provider is registered but its channel is unreachable or
    /// disabled - skipped, not an error.
    Unavailable,
    /// The provider ran the step and it failed - `detail` explains.
    Failed,
}
