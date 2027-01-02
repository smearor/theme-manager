//! `ProviderReportFields`/`ProviderReportWire` - selection marker
//! and decode shape for the `ProviderReport` object.

use cynic::QueryFragment;
use serde::Deserialize;
use theme_manager_model::ProviderReport;

use crate::wire::ProviderNameWire;
use crate::wire::ProviderStatusWire;

/// The `ProviderReport` selection.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "ProviderReport",
    schema_path = "../graphql/schema.graphql",
    schema_module = "theme_manager_model::schema"
)]
pub(crate) struct ProviderReportFields {
    /// `provider` field.
    provider: ProviderNameWire,
    /// `status` field.
    status: ProviderStatusWire,
    /// `detail` field.
    detail: String,
}

/// The `ProviderReport` object in its wire shape.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProviderReportWire {
    /// The provider that ran (or skipped) the step.
    pub provider: ProviderNameWire,
    /// The outcome.
    pub status: ProviderStatusWire,
    /// Human-readable detail.
    pub detail: String,
}

impl From<ProviderReportWire> for ProviderReport {
    fn from(wire: ProviderReportWire) -> Self {
        ProviderReport {
            provider: wire.provider.into(),
            status: wire.status.into(),
            detail: wire.detail,
        }
    }
}
