//! Tool argument structs - one file per tool, `Deserialize` +
//! `JsonSchema` for the rmcp parameter surface.

mod clear_target_overrides;
mod set_follow;
mod set_target_mode;
mod theme_get;
mod theme_name;

pub use clear_target_overrides::ClearTargetOverridesArgs;
pub use set_follow::SetFollowArgs;
pub use set_target_mode::SetTargetModeArgs;
pub use theme_get::ThemeGetArgs;
pub use theme_name::ThemeNameArgs;
