use crate::ApplyPlan;
use crate::ApplyReport;
use crate::Label;
use crate::NamedColors;
use crate::ProviderName;
use crate::StyleMode;
use crate::ThemeName;
use crate::WallpaperId;
use serde::Deserialize;
use serde::Serialize;
use smearor_theme_model::StyleProperty;

/// Everything the engine publishes on the broadcast channel (§8.6).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DomainEvent {
    /// The active theme changed (before provider execution).
    ThemeChanged {
        /// The newly active theme.
        theme: ThemeName,
    },
    /// A theme rollout completed - carries the per-provider reports.
    ThemeApplied {
        /// The applied theme.
        theme: ThemeName,
        /// The aggregated provider reports.
        report: ApplyReport,
    },
    /// A preview plan was computed without applying it.
    ThemePreviewed {
        /// The previewed theme.
        theme: ThemeName,
        /// The computed plan.
        plan: ApplyPlan,
    },
    /// A target's `StyleMode` changed.
    TargetModeChanged {
        /// The PM label of the target.
        target: Label,
        /// The new mode.
        mode: StyleMode,
    },
    /// A wallpaper hint was derived into named colors and pushed.
    FollowDerived {
        /// The item that carried the hint.
        wallpaper: WallpaperId,
        /// The derived colors that were pushed.
        colors: NamedColors,
    },
    /// The global follow switch changed.
    FollowToggled {
        /// The new state.
        enabled: bool,
    },
    /// Config and themes were reloaded successfully.
    ConfigReloaded,
    /// A provider reported itself unreachable during an apply.
    ProviderUnavailable {
        /// The provider that is not reachable.
        provider: ProviderName,
    },
    /// A manual `Style1` write on a managed target was observed
    /// (Phase 8 conflict observation).
    StyleOverrideObserved {
        /// The PM label of the target.
        label: Label,
        /// The property that was written.
        property: StyleProperty,
    },
}
