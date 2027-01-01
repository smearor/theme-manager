use async_graphql::Json;
use theme_manager_model::ApplyPlan;
use theme_manager_model::ApplyReport;
use theme_manager_model::DomainEvent;
use theme_manager_model::Label;
use theme_manager_model::NamedColors;
use theme_manager_model::ProviderName;
use theme_manager_model::StyleMode;
use theme_manager_model::StyleProperty;
use theme_manager_model::ThemeName;
use theme_manager_model::WallpaperId;

use super::EventKind;

/// A [`DomainEvent`] flattened into one wire object: `kind` tells
/// which payload fields are populated, everything else stays `null`.
/// Clients switch on `kind` instead of matching a tagged union - the
/// flattened shape keeps `lagged` expressible as a regular event.
#[derive(async_graphql::SimpleObject, Debug, Clone)]
pub struct ThemeEvent {
    /// Which event this is.
    pub kind: EventKind,
    /// `ThemeChanged`/`ThemeApplied`/`ThemePreviewed`: the theme.
    pub theme: Option<ThemeName>,
    /// `ThemeApplied`: the aggregated provider reports.
    pub report: Option<ApplyReport>,
    /// `ThemePreviewed`: the computed plan.
    pub plan: Option<ApplyPlan>,
    /// `TargetModeChanged`: the affected target's label.
    pub target: Option<Label>,
    /// `TargetModeChanged`: the new mode.
    pub mode: Option<StyleMode>,
    /// `FollowDerived`: the wallpaper item that carried the hint.
    pub wallpaper: Option<WallpaperId>,
    /// `FollowDerived`: the derived named colors.
    pub colors: Option<Json<NamedColors>>,
    /// `FollowToggled`: the new state.
    pub enabled: Option<bool>,
    /// `ProviderUnavailable`: the unreachable provider.
    pub provider: Option<ProviderName>,
    /// `StyleOverrideObserved`: the target's label.
    pub label: Option<Label>,
    /// `StyleOverrideObserved`: the written property.
    pub property: Option<Json<StyleProperty>>,
    /// `LAGGED`: how many events were dropped before this one.
    pub skipped: Option<u64>,
}

impl ThemeEvent {
    /// The synthetic lag notification - broadcast receivers drop the
    /// oldest events under back-pressure; subscribers learn the gap
    /// instead of missing it silently.
    pub fn lagged(skipped: u64) -> Self {
        Self {
            kind: EventKind::Lagged,
            theme: None,
            report: None,
            plan: None,
            target: None,
            mode: None,
            wallpaper: None,
            colors: None,
            enabled: None,
            provider: None,
            label: None,
            property: None,
            skipped: Some(skipped),
        }
    }
}

impl From<&DomainEvent> for ThemeEvent {
    fn from(event: &DomainEvent) -> Self {
        let mut wire = Self::lagged(0);
        wire.skipped = None;
        wire.kind = EventKind::from(event);
        match event {
            DomainEvent::ThemeChanged { theme } => wire.theme = Some(theme.clone()),
            DomainEvent::ThemeApplied { theme, report } => {
                wire.theme = Some(theme.clone());
                wire.report = Some(report.clone());
            }
            DomainEvent::ThemePreviewed { theme, plan } => {
                wire.theme = Some(theme.clone());
                wire.plan = Some(plan.clone());
            }
            DomainEvent::TargetModeChanged { target, mode } => {
                wire.target = Some(target.clone());
                wire.mode = Some(*mode);
            }
            DomainEvent::FollowDerived { wallpaper, colors } => {
                wire.wallpaper = Some(wallpaper.clone());
                wire.colors = Some(Json(colors.clone()));
            }
            DomainEvent::FollowToggled { enabled } => wire.enabled = Some(*enabled),
            DomainEvent::ConfigReloaded => {}
            DomainEvent::ProviderUnavailable { provider } => wire.provider = Some(*provider),
            DomainEvent::StyleOverrideObserved { label, property } => {
                wire.label = Some(label.clone());
                wire.property = Some(Json(property.clone()));
            }
        }
        wire
    }
}
