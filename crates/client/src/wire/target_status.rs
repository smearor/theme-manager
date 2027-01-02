//! `TargetStatusFields`/`TargetStatusWire` - selection marker and
//! decode shape for the `TargetStatus` object.

use cynic::QueryFragment;
use serde::Deserialize;
use theme_manager_model::Label;
use theme_manager_model::TargetStatus;

use crate::wire::StyleModeWire;

/// The `TargetStatus` selection.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "TargetStatus",
    schema_path = "../graphql/schema.graphql",
    schema_module = "theme_manager_model::schema"
)]
pub(crate) struct TargetStatusFields {
    /// `label` field.
    label: Label,
    /// `configuredMode` field.
    configured_mode: Option<StyleModeWire>,
    /// `reportedMode` field.
    reported_mode: Option<StyleModeWire>,
    /// `effectiveMode` field.
    effective_mode: StyleModeWire,
    /// `lastManualWrite` field.
    last_manual_write: Option<String>,
}

/// The `TargetStatus` object in its wire shape.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TargetStatusWire {
    /// The PM label of the target.
    pub label: Label,
    /// The mode from `[targets]` config.
    pub configured_mode: Option<StyleModeWire>,
    /// The mode the app self-reported.
    pub reported_mode: Option<StyleModeWire>,
    /// The resolved participation mode.
    pub effective_mode: StyleModeWire,
    /// Last observed manual `Style1` write's property name.
    pub last_manual_write: Option<String>,
}

impl From<TargetStatusWire> for TargetStatus {
    fn from(wire: TargetStatusWire) -> Self {
        TargetStatus {
            label: wire.label,
            configured_mode: wire.configured_mode.map(Into::into),
            reported_mode: wire.reported_mode.map(Into::into),
            effective_mode: wire.effective_mode.into(),
            last_manual_write: wire.last_manual_write,
        }
    }
}
