//! `SetTargetModeArgs` - argument of `theme_set_target_mode`.

use schemars::JsonSchema;
use serde::Deserialize;
use theme_manager_model::Label;
use theme_manager_model::StyleMode;

/// A style target plus the participation mode to set.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetTargetModeArgs {
    /// The style target's label.
    pub target: Label,
    /// The participation mode to set.
    pub mode: StyleMode,
}
