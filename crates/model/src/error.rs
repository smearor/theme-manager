use thiserror::Error;

/// The invariant violations of the domain vocabulary.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ModelError {
    /// A required non-empty name (`ThemeName`, `ProviderName`,
    /// `Label`, external ids) was empty or whitespace-only.
    #[error("{kind} must not be empty")]
    EmptyName { kind: &'static str },
    /// A key in the theme's `fragments` map does not name a known
    /// provider channel.
    #[error("unknown provider key '{key}' (expected one of: style, hyprland, wallpaper, portal)")]
    UnknownProvider { key: String },
    /// An enum wire value did not match any variant.
    #[error("unknown {kind} '{input}'")]
    UnknownValue { kind: &'static str, input: String },
    /// A fragment map carried more than one provider key.
    #[error("fragment must carry exactly one provider key")]
    MultipleFragmentKeys,
    /// `WallpaperRef` must select exactly one of scene/playlist/item.
    #[error("wallpaper fragment must select exactly one of scene, playlist, item")]
    AmbiguousWallpaperFragment,
    /// A `stylesheet` table carried neither `inline` nor `file`, or both.
    #[error("stylesheet must set exactly one of inline, file")]
    AmbiguousStylesheet,
}
