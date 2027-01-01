use crate::ProviderName;
use crate::ThemeName;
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
    /// `WallpaperFragment` must select exactly one of scene/playlist/item.
    #[error("wallpaper fragment must select exactly one of scene, playlist, item")]
    AmbiguousWallpaperFragment,
    /// A `stylesheet` table carried neither `inline` nor `file`, or both.
    #[error("stylesheet must set exactly one of inline, file")]
    AmbiguousStylesheet,
    /// A theme declares no provider fragment - applying it would do
    /// nothing.
    #[error("theme '{theme}' carries no provider fragment")]
    EmptyThemeFragments {
        /// The theme without fragments.
        theme: ThemeName,
    },
    /// A provider fragment carries no effective payload - applying it
    /// would emit a step that does nothing.
    #[error("{provider} fragment in {owner} is empty")]
    VacuousProviderFragment {
        /// Where the empty fragment lives (theme or target).
        owner: String,
        /// The provider channel that would do nothing.
        provider: ProviderName,
    },
    /// A `named_colors` value does not parse into the
    /// `io.smearor.*` color vocabulary (`smearor-commons-color`).
    #[error("invalid color '{value}' for named color '{name}' in {owner}")]
    InvalidNamedColor {
        /// Where the offending entry lives (theme or target).
        owner: String,
        /// The named-color key.
        name: String,
        /// The value that failed to parse.
        value: String,
    },
}
