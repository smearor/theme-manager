//! The seeded `themes.toml` content for first-run installs.

/// The seeded `themes.toml`: the Smearor default (`mode = "system"`,
/// style + hyprland + wallpaper + portal fragments) and the
/// Halloween example (`mode = "dark"`, wallpaper-follow opted in).
pub(crate) const DEFAULT_THEMES: &str = include_str!("default_themes.toml");
