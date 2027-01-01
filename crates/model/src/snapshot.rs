use crate::ApplyReport;
use crate::EffectiveMode;
use crate::TargetStatus;
use crate::ThemeInfo;
use crate::ThemeName;
use serde::Deserialize;
use serde::Serialize;

/// The watch-channel projection clients render from (§8.7).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::SimpleObject))]
pub struct ThemeSnapshot {
    /// All configured themes as display projections.
    pub themes: Vec<ThemeInfo>,
    /// The currently applied theme (`None` = none applied yet).
    pub current_theme: Option<ThemeName>,
    /// The resolved dark/light mode of the last apply.
    pub effective_mode: EffectiveMode,
    /// Whether the follow pipeline is enabled globally.
    pub follow_enabled: bool,
    /// Participation state per configured/observed target.
    pub targets: Vec<TargetStatus>,
    /// The most recent rollout including per-provider reports.
    pub last_apply: Option<ApplyReport>,
}

impl ThemeSnapshot {
    /// The configured theme names - the `AvailableThemes`
    /// projection in name order.
    pub fn theme_names(&self) -> Vec<ThemeName> {
        self.themes.iter().map(|info| info.name.clone()).collect()
    }
}
