use crate::EffectiveMode;
use crate::ModelError;
use serde::Deserialize;
use serde::Serialize;
use smearor_theme_model::ColorScheme;
use std::fmt;
use std::str::FromStr;

/// Whether a theme prefers dark, light or follows the system scheme
/// (`mode = "dark" | "light" | "system"` in `themes.toml`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::Enum))]
pub enum ThemeMode {
    /// Resolve dark/light from the system color-scheme at apply time.
    #[default]
    System,
    /// Always apply the dark sets.
    Dark,
    /// Always apply the light sets (falling back to dark sets where
    /// a fragment does not provide light).
    Light,
}

impl ThemeMode {
    /// Resolves this preferred mode against the last known system
    /// `ColorScheme` (§8.4).
    ///
    /// `System` follows the scheme; `Prefer*` and `Force*` count
    /// alike (the prefer/force distinction lives inside the apps,
    /// not in the rollout). `ColorScheme::Default` - the portal's
    /// "no preference" - resolves dark, the Smearor desktop default.
    pub fn resolve(&self, scheme: ColorScheme) -> EffectiveMode {
        match self {
            ThemeMode::Dark => EffectiveMode::Dark,
            ThemeMode::Light => EffectiveMode::Light,
            ThemeMode::System => match scheme {
                ColorScheme::PreferLight | ColorScheme::ForceLight => EffectiveMode::Light,
                ColorScheme::Default | ColorScheme::PreferDark | ColorScheme::ForceDark => EffectiveMode::Dark,
            },
        }
    }
}

impl fmt::Display for ThemeMode {
    /// Canonical string form: `"system"`, `"dark"` or `"light"`.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            ThemeMode::System => "system",
            ThemeMode::Dark => "dark",
            ThemeMode::Light => "light",
        };
        formatter.write_str(name)
    }
}

impl FromStr for ThemeMode {
    type Err = ModelError;

    /// Parses the `Display` form.
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "system" => Ok(ThemeMode::System),
            "dark" => Ok(ThemeMode::Dark),
            "light" => Ok(ThemeMode::Light),
            _ => Err(ModelError::UnknownValue {
                kind: "ThemeMode",
                input: value.to_string(),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ThemeMode;
    use crate::EffectiveMode;
    use smearor_theme_model::ColorScheme;
    use std::str::FromStr;

    #[test]
    fn mode_round_trips_through_strings() {
        for mode in [ThemeMode::System, ThemeMode::Dark, ThemeMode::Light] {
            assert_eq!(ThemeMode::from_str(&mode.to_string()), Ok(mode));
        }
    }

    #[test]
    fn rejects_unknown_modes() {
        assert!(ThemeMode::from_str("auto").is_err());
    }

    #[test]
    fn explicit_modes_ignore_the_scheme() {
        for scheme in [ColorScheme::Default, ColorScheme::PreferLight, ColorScheme::ForceDark] {
            assert_eq!(ThemeMode::Dark.resolve(scheme), EffectiveMode::Dark);
            assert_eq!(ThemeMode::Light.resolve(scheme), EffectiveMode::Light);
        }
    }

    #[test]
    fn system_follows_the_scheme() {
        assert_eq!(ThemeMode::System.resolve(ColorScheme::PreferLight), EffectiveMode::Light);
        assert_eq!(ThemeMode::System.resolve(ColorScheme::ForceLight), EffectiveMode::Light);
        assert_eq!(ThemeMode::System.resolve(ColorScheme::PreferDark), EffectiveMode::Dark);
        assert_eq!(ThemeMode::System.resolve(ColorScheme::ForceDark), EffectiveMode::Dark);
    }

    #[test]
    fn system_without_preference_defaults_dark() {
        assert_eq!(ThemeMode::System.resolve(ColorScheme::Default), EffectiveMode::Dark);
    }
}
