use crate::Label;
use crate::StyleMode;
use serde::Deserialize;
use serde::Serialize;

/// The snapshot view of one style target: configured mode, what the
/// app self-reported, and the resolved effective mode.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::SimpleObject))]
pub struct TargetStatus {
    /// The PM label of the target.
    pub label: Label,
    /// The mode from `[targets]` config (`None` = unconfigured).
    pub configured_mode: Option<StyleMode>,
    /// The mode the app reported via `ReportStyle`/`StyleMode`
    /// (`None` = nothing reported yet).
    pub reported_mode: Option<StyleMode>,
    /// The resolved participation mode (self-report > config >
    /// `fixed` default; `none` is never overridable).
    pub effective_mode: StyleMode,
    /// Property name of the last observed manual `Style1` write
    /// (conflict observation, Phase 8).
    pub last_manual_write: Option<String>,
}
