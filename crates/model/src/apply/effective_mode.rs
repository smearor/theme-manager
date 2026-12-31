use crate::ModelError;
use serde::Deserialize;
use serde::Serialize;
use std::fmt;
use std::str::FromStr;

/// The resolved dark/light choice of an apply - the engine computes
/// it from `ThemeMode` × the last known `ColorScheme` (§8.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EffectiveMode {
    /// The dark sets are applied.
    #[default]
    Dark,
    /// The light sets are applied (fragments fall back to dark).
    Light,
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
