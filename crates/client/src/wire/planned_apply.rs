//! `PlannedApplyFields`/`PlannedApplyWire` - selection marker and
//! decode shape for the `PlannedApply` object.

use cynic::QueryFragment;
use serde::Deserialize;
use theme_manager_model::PlannedApply;
use theme_manager_model::ResolvedFragment;

use crate::wire::JsonValue;
use crate::wire::ProviderNameWire;

/// The `PlannedApply` selection.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "PlannedApply",
    schema_path = "../graphql/schema.graphql",
    schema_module = "theme_manager_model::schema"
)]
pub(crate) struct PlannedApplyFields {
    /// `provider` field.
    provider: ProviderNameWire,
    /// `payload` field.
    payload: JsonValue,
}

/// The `PlannedApply` object in its wire shape - `payload` is the
/// resolved fragment in its serde shape (`{kind, value}`), decoded
/// directly into the model type.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PlannedApplyWire {
    /// The provider channel this step belongs to.
    pub provider: ProviderNameWire,
    /// The resolved fragment payload.
    pub payload: ResolvedFragment,
}

impl From<PlannedApplyWire> for PlannedApply {
    fn from(wire: PlannedApplyWire) -> Self {
        PlannedApply {
            provider: wire.provider.into(),
            payload: wire.payload,
        }
    }
}
