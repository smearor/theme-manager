//! `ApplyReportFields`/`ApplyReportWire` - selection marker and
//! decode shape for the `ApplyReport` object.

use cynic::QueryFragment;
use serde::Deserialize;
use std::time::Instant;
use theme_manager_model::ApplyReport;
use theme_manager_model::ProviderReport;
use theme_manager_model::ThemeName;

use crate::wire::ProviderReportFields;
use crate::wire::ProviderReportWire;

/// The `ApplyReport` selection.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "ApplyReport",
    schema_path = "../graphql/schema.graphql",
    schema_module = "theme_manager_model::schema"
)]
pub(crate) struct ApplyReportFields {
    /// `theme` field.
    theme: ThemeName,
    /// `reports` field.
    reports: Vec<ProviderReportFields>,
}

/// The `ApplyReport` object in its wire shape.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ApplyReportWire {
    /// The theme that was applied.
    pub theme: ThemeName,
    /// One report per executed/skipped provider step.
    pub reports: Vec<ProviderReportWire>,
}

impl From<ApplyReportWire> for ApplyReport {
    fn from(wire: ApplyReportWire) -> Self {
        ApplyReport {
            theme: wire.theme,
            reports: wire.reports.into_iter().map(ProviderReport::from).collect(),
            // Local receipt time - the wire carries no timestamp.
            applied_at: Instant::now(),
        }
    }
}
