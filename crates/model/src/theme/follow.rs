use serde::Deserialize;
use serde::Serialize;

/// Follow-mode opt-in of a theme (`[themes.follow] enabled = true`):
/// whether wallpaper `palette_hint`s may adapt this theme's targets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct FollowConfig {
    /// `true` allows derived styles from wallpaper hints.
    #[serde(default)]
    pub enabled: bool,
}
