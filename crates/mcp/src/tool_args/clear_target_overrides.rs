//! `ClearTargetOverridesArgs` - argument of
//! `theme_clear_target_overrides`.

use schemars::JsonSchema;
use serde::Deserialize;
use theme_manager_model::Label;

/// The style target whose permanent named-color overrides are
/// cleared.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct ClearTargetOverridesArgs {
    /// The style target's label.
    pub target: Label,
}
