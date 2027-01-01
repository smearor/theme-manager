use crate::Label;
use crate::NamedColors;
use crate::StyleMode;
use serde::Deserialize;
use serde::Serialize;

/// A style target as configured in `themes.toml`'s `[targets]`
/// section: its participation mode plus permanent named-color
/// overrides layered on top of every rollout.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ThemeTarget {
    /// The PM label of the target.
    pub label: Label,
    /// How the target participates.
    pub mode: StyleMode,
    /// Per-target overrides - applied on top of theme colors and
    /// derived hints alike.
    #[serde(default)]
    pub overrides: NamedColors,
}
