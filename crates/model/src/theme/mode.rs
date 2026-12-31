use crate::ModelError;
use serde::Deserialize;
use serde::Serialize;
use std::fmt;
use std::str::FromStr;

/// Whether a theme prefers dark, light or follows the system scheme
/// (`mode = "dark" | "light" | "system"` in `themes.toml`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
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
}
