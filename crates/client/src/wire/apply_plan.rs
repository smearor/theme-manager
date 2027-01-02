//! `ApplyPlanFields`/`ApplyPlanWire` - selection marker and decode
//! shape for the `ApplyPlan` object.

use cynic::QueryFragment;
use serde::Deserialize;
use theme_manager_model::ApplyPlan;
use theme_manager_model::PlannedApply;
use theme_manager_model::ThemeName;

use crate::wire::EffectiveModeWire;
use crate::wire::PlannedApplyFields;
use crate::wire::PlannedApplyWire;

/// The `ApplyPlan` selection.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "ApplyPlan",
    schema_path = "../graphql/schema.graphql",
    schema_module = "theme_manager_model::schema"
)]
pub(crate) struct ApplyPlanFields {
    /// `theme` field.
    theme: ThemeName,
    /// `effectiveMode` field.
    effective_mode: EffectiveModeWire,
    /// `steps` field.
    steps: Vec<PlannedApplyFields>,
}

/// The `ApplyPlan` object in its wire shape.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ApplyPlanWire {
    /// The theme this plan rolls out.
    pub theme: ThemeName,
    /// The resolved dark/light choice of this apply.
    pub effective_mode: EffectiveModeWire,
    /// One step per fragment, in provider order.
    pub steps: Vec<PlannedApplyWire>,
}

impl From<ApplyPlanWire> for ApplyPlan {
    fn from(wire: ApplyPlanWire) -> Self {
        ApplyPlan {
            theme: wire.theme,
            effective_mode: wire.effective_mode.into(),
            steps: wire.steps.into_iter().map(PlannedApply::from).collect(),
        }
    }
}
