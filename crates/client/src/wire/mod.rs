//! Selection fragments and decode targets for the wire shapes.
//!
//! The `QueryFragment` structs are selection markers only - cynic
//! derives the document from them and checks every field against
//! `schema.graphql` at compile time; the response decodes through
//! the `*Wire` types' `Deserialize` (the schema's camelCase fields)
//! and converts into model types - the model's own serde names are
//! snake_case and its enums serialize lowercase, neither matches
//! the GraphQL wire vocabulary.

mod applied;
mod apply_plan;
mod apply_report;
mod effective_mode;
mod json;
mod planned_apply;
mod provider_name;
mod provider_report;
mod provider_status;
mod style_mode;
mod target_status;
mod theme_event;
mod theme_info;
mod theme_mode;
mod theme_snapshot;

pub(crate) use applied::AppliedFields;
pub(crate) use applied::AppliedWire;
pub(crate) use apply_plan::ApplyPlanFields;
pub(crate) use apply_plan::ApplyPlanWire;
pub(crate) use apply_report::ApplyReportFields;
pub(crate) use apply_report::ApplyReportWire;
pub(crate) use effective_mode::EffectiveModeWire;
pub(crate) use json::JsonValue;
pub(crate) use planned_apply::PlannedApplyFields;
pub(crate) use planned_apply::PlannedApplyWire;
pub(crate) use provider_name::ProviderNameWire;
pub(crate) use provider_report::ProviderReportFields;
pub(crate) use provider_report::ProviderReportWire;
pub(crate) use provider_status::ProviderStatusWire;
pub(crate) use style_mode::StyleModeWire;
pub(crate) use target_status::TargetStatusFields;
pub(crate) use target_status::TargetStatusWire;
pub(crate) use theme_event::ThemeEventFields;
pub(crate) use theme_event::ThemeEventWire;
pub(crate) use theme_info::ThemeInfoFields;
pub(crate) use theme_info::ThemeInfoWire;
pub(crate) use theme_mode::ThemeModeWire;
pub(crate) use theme_snapshot::ThemeSnapshotFields;
pub(crate) use theme_snapshot::ThemeSnapshotWire;
