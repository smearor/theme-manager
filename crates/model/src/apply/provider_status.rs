use crate::ModelError;
use serde::Deserialize;
use serde::Serialize;
use std::fmt;
use std::str::FromStr;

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

impl fmt::Display for ProviderStatus {
    /// The serde/lowercase wire name: `applied`, `unavailable` or
    /// `failed`.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Applied => "applied",
            Self::Unavailable => "unavailable",
            Self::Failed => "failed",
        })
    }
}

impl FromStr for ProviderStatus {
    type Err = ModelError;

    /// Parses the `Display` form back; unknown values become
    /// `ModelError::UnknownValue`.
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "applied" => Ok(Self::Applied),
            "unavailable" => Ok(Self::Unavailable),
            "failed" => Ok(Self::Failed),
            _ => Err(ModelError::UnknownValue {
                kind: "provider status",
                input: value.to_string(),
            }),
        }
    }
}
