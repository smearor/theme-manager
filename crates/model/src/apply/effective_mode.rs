use crate::ModelError;
use serde::Deserialize;
use serde::Serialize;
use smearor_theme_model::ColorScheme;
use std::fmt;
use std::str::FromStr;

/// The resolved dark/light choice of an apply - the engine computes
/// it from `ThemeMode` × the last known `ColorScheme` (§8.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::Enum))]
pub enum EffectiveMode {
    /// The dark sets are applied.
    #[default]
    Dark,
    /// The light sets are applied (fragments fall back to dark).
    Light,
}

/// The `color-scheme` value the apply pushes onto `Style1` targets -
/// `prefer-*`, not `force-*`: the app's own declaration still wins
/// (§4). `EffectiveMode` being the local type parameter keeps this
/// orphan-legal.
impl From<EffectiveMode> for ColorScheme {
    fn from(mode: EffectiveMode) -> Self {
        match mode {
            EffectiveMode::Dark => ColorScheme::PreferDark,
            EffectiveMode::Light => ColorScheme::PreferLight,
        }
    }
}

impl fmt::Display for EffectiveMode {
    /// Canonical string form: `"dark"` or `"light"`.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            EffectiveMode::Dark => "dark",
            EffectiveMode::Light => "light",
        })
    }
}

impl FromStr for EffectiveMode {
    type Err = ModelError;

    /// Parses the `Display` form.
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "dark" => Ok(EffectiveMode::Dark),
            "light" => Ok(EffectiveMode::Light),
            _ => Err(ModelError::UnknownValue {
                kind: "EffectiveMode",
                input: value.to_string(),
            }),
        }
    }
}
