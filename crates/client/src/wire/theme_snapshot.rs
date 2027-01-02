//! `ThemeSnapshotFields`/`ThemeSnapshotWire` - selection marker and
//! decode shape for the `ThemeSnapshot` object.

use cynic::QueryFragment;
use serde::Deserialize;
use theme_manager_model::TargetStatus;
use theme_manager_model::ThemeSnapshot;

use crate::wire::ApplyReportFields;
use crate::wire::ApplyReportWire;
use crate::wire::EffectiveModeWire;
use crate::wire::TargetStatusFields;
use crate::wire::TargetStatusWire;
use crate::wire::ThemeInfoFields;
use crate::wire::ThemeInfoWire;
use theme_manager_model::ThemeInfo;
use theme_manager_model::ThemeName;

/// The `ThemeSnapshot` selection.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "ThemeSnapshot",
    schema_path = "../graphql/schema.graphql",
    schema_module = "theme_manager_model::schema"
)]
pub(crate) struct ThemeSnapshotFields {
    /// `themes` field.
    themes: Vec<ThemeInfoFields>,
    /// `currentTheme` field.
    current_theme: Option<ThemeName>,
    /// `effectiveMode` field.
    effective_mode: EffectiveModeWire,
    /// `followEnabled` field.
    follow_enabled: bool,
    /// `targets` field.
    targets: Vec<TargetStatusFields>,
    /// `lastApply` field.
    last_apply: Option<ApplyReportFields>,
}

/// The `ThemeSnapshot` object in its wire shape.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ThemeSnapshotWire {
    /// All configured themes as display projections.
    pub themes: Vec<ThemeInfoWire>,
    /// The currently applied theme.
    pub current_theme: Option<ThemeName>,
    /// The resolved dark/light mode of the last apply.
    pub effective_mode: EffectiveModeWire,
    /// Whether the follow pipeline is enabled globally.
    pub follow_enabled: bool,
    /// Participation state per configured/observed target.
    pub targets: Vec<TargetStatusWire>,
    /// The most recent rollout including per-provider reports.
    pub last_apply: Option<ApplyReportWire>,
}

impl From<ThemeSnapshotWire> for ThemeSnapshot {
    fn from(wire: ThemeSnapshotWire) -> Self {
        ThemeSnapshot {
            themes: wire.themes.into_iter().map(ThemeInfo::from).collect(),
            current_theme: wire.current_theme,
            effective_mode: wire.effective_mode.into(),
            follow_enabled: wire.follow_enabled,
            targets: wire.targets.into_iter().map(TargetStatus::from).collect(),
            last_apply: wire.last_apply.map(Into::into),
        }
    }
}
