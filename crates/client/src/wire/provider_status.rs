//! `ProviderStatusWire` - the `ProviderStatus` enum's wire shape.

use serde::Deserialize;
use serde::Serialize;
use theme_manager_model::ProviderStatus;
use theme_manager_model::schema;

/// Wire decode for `ProviderStatus` (one provider step's outcome
/// class).
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum ProviderStatusWire {
    /// The fragment was applied successfully.
    Applied,
    /// The provider channel is unreachable or disabled.
    Unavailable,
    /// The provider ran the step and it failed.
    Failed,
}

impl From<ProviderStatusWire> for ProviderStatus {
    fn from(wire: ProviderStatusWire) -> Self {
        match wire {
            ProviderStatusWire::Applied => ProviderStatus::Applied,
            ProviderStatusWire::Unavailable => ProviderStatus::Unavailable,
            ProviderStatusWire::Failed => ProviderStatus::Failed,
        }
    }
}

impl cynic::Enum for ProviderStatusWire {
    type SchemaType = schema::ProviderStatus;
}

cynic::impl_coercions!(ProviderStatusWire, schema::ProviderStatus);
