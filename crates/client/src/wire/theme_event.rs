//! `ThemeEventFields`/`ThemeEventWire` - selection marker and
//! decode shape for the flattened `ThemeEvent` object; the wire
//! shape reconstructs the `DomainEvent` tagged union.

use cynic::QueryFragment;
use serde::Deserialize;
use smearor_theme_model::NamedColors;
use smearor_theme_model::StyleProperty;
use theme_manager_model::DomainEvent;
use theme_manager_model::Label;
use theme_manager_model::ThemeName;
use theme_manager_model::WallpaperId;

use crate::ClientError;
use crate::EventKind;
use crate::ThemeEvent;
use crate::wire::ApplyPlanFields;
use crate::wire::ApplyPlanWire;
use crate::wire::ApplyReportFields;
use crate::wire::ApplyReportWire;
use crate::wire::JsonValue;
use crate::wire::ProviderNameWire;
use crate::wire::StyleModeWire;

/// The `ThemeEvent` selection - every payload field is selected;
/// `kind` says which are populated.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "ThemeEvent",
    schema_path = "../graphql/schema.graphql",
    schema_module = "theme_manager_model::schema"
)]
pub(crate) struct ThemeEventFields {
    /// `kind` field.
    kind: EventKind,
    /// `theme` field.
    theme: Option<ThemeName>,
    /// `report` field.
    report: Option<ApplyReportFields>,
    /// `plan` field.
    plan: Option<ApplyPlanFields>,
    /// `target` field.
    target: Option<Label>,
    /// `mode` field.
    mode: Option<StyleModeWire>,
    /// `wallpaper` field.
    wallpaper: Option<WallpaperId>,
    /// `colors` field.
    colors: Option<JsonValue>,
    /// `enabled` field.
    enabled: Option<bool>,
    /// `provider` field.
    provider: Option<ProviderNameWire>,
    /// `label` field.
    label: Option<Label>,
    /// `property` field.
    property: Option<JsonValue>,
    /// `skipped` field.
    skipped: Option<i32>,
}

/// The flattened `ThemeEvent` object in its wire shape - `kind`
/// decides which payload fields carry values; the rest decode as
/// `None`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ThemeEventWire {
    /// Which event this is.
    pub kind: EventKind,
    /// `ThemeChanged`/`ThemeApplied`/`ThemePreviewed`: the theme.
    pub theme: Option<ThemeName>,
    /// `ThemeApplied`: the aggregated provider reports.
    pub report: Option<ApplyReportWire>,
    /// `ThemePreviewed`: the computed plan.
    pub plan: Option<ApplyPlanWire>,
    /// `TargetModeChanged`: the affected target's label.
    pub target: Option<Label>,
    /// `TargetModeChanged`: the new mode.
    pub mode: Option<StyleModeWire>,
    /// `FollowDerived`: the wallpaper item that carried the hint.
    pub wallpaper: Option<WallpaperId>,
    /// `FollowDerived`: the derived named colors.
    pub colors: Option<serde_json::Value>,
    /// `FollowToggled`: the new state.
    pub enabled: Option<bool>,
    /// `ProviderUnavailable`: the unreachable provider.
    pub provider: Option<ProviderNameWire>,
    /// `StyleOverrideObserved`: the target's label.
    pub label: Option<Label>,
    /// `StyleOverrideObserved`: the written property.
    pub property: Option<serde_json::Value>,
    /// `LAGGED`: how many events were dropped before this one.
    pub skipped: Option<u64>,
}

impl TryFrom<ThemeEventWire> for ThemeEvent {
    type Error = ClientError;

    /// Reconstructs the [`DomainEvent`] tagged union - a missing
    /// payload field for the declared `kind` is a protocol
    /// violation.
    fn try_from(wire: ThemeEventWire) -> Result<Self, ClientError> {
        /// Extracts a required payload field or fails as a protocol
        /// violation.
        fn required<T>(field: Option<T>, name: &str) -> Result<T, ClientError> {
            field.ok_or_else(|| ClientError::Protocol(format!("event of kind declared but missing '{name}'")))
        }
        let domain = match wire.kind {
            EventKind::ThemeChanged => DomainEvent::ThemeChanged {
                theme: required(wire.theme, "theme")?,
            },
            EventKind::ThemeApplied => DomainEvent::ThemeApplied {
                theme: required(wire.theme, "theme")?,
                report: required(wire.report, "report")?.into(),
            },
            EventKind::ThemePreviewed => DomainEvent::ThemePreviewed {
                theme: required(wire.theme, "theme")?,
                plan: required(wire.plan, "plan")?.into(),
            },
            EventKind::TargetModeChanged => DomainEvent::TargetModeChanged {
                target: required(wire.target, "target")?,
                mode: required(wire.mode, "mode")?.into(),
            },
            EventKind::FollowDerived => DomainEvent::FollowDerived {
                wallpaper: required(wire.wallpaper, "wallpaper")?,
                colors: NamedColors::deserialize(required(wire.colors, "colors")?).map_err(ClientError::Decode)?,
            },
            EventKind::FollowToggled => DomainEvent::FollowToggled {
                enabled: required(wire.enabled, "enabled")?,
            },
            EventKind::ConfigReloaded => DomainEvent::ConfigReloaded,
            EventKind::ProviderUnavailable => DomainEvent::ProviderUnavailable {
                provider: required(wire.provider, "provider")?.into(),
            },
            EventKind::StyleOverrideObserved => DomainEvent::StyleOverrideObserved {
                label: required(wire.label, "label")?,
                property: StyleProperty::deserialize(required(wire.property, "property")?).map_err(ClientError::Decode)?,
            },
            EventKind::Lagged => {
                return Ok(ThemeEvent::Lagged {
                    skipped: wire.skipped.unwrap_or(0),
                });
            }
        };
        Ok(ThemeEvent::Domain(domain))
    }
}
