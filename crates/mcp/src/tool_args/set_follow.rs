//! `SetFollowArgs` - argument of `theme_set_follow`.

use schemars::JsonSchema;
use serde::Deserialize;

/// The follow switch's new state.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetFollowArgs {
    /// `true` enables the wallpaper-hint follow pipeline.
    pub enabled: bool,
}
