use crate::ModelError;
use serde::Deserialize;
use serde::Serialize;
use std::fmt;
use std::str::FromStr;

/// How a target participates in theme rollouts - the `StyleMode`
/// property of `io.smearor.Style1` (`"none"`, `"fixed"`,
/// `"remember"`, `"follow"`).
///
/// Lives in `theme-manager-model` for Phase 1; Phase 2 moves the
/// canonical type into `smearor-theme-model` (the Style1 contract
/// crate) and this becomes a re-export.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StyleMode {
    /// Target is never styled (app self-declaration always wins).
    None,
    /// Theme applies; manual `Style1` writes stay until the next apply.
    #[default]
    Fixed,
    /// Like `fixed`; the daemon persists the last rollout per target
    /// and re-applies it after restart/respawn.
    Remember,
    /// Like `remember`; additionally wallpaper `palette_hint`s derive
    /// styles onto the target (the chameleon).
    Follow,
}

impl fmt::Display for StyleMode {
    /// Canonical string form: `"none"`, `"fixed"`, `"remember"` or
    /// `"follow"`.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            StyleMode::None => "none",
            StyleMode::Fixed => "fixed",
            StyleMode::Remember => "remember",
            StyleMode::Follow => "follow",
        };
        formatter.write_str(name)
    }
}

impl FromStr for StyleMode {
    type Err = ModelError;

    /// Parses the `Display` form.
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "none" => Ok(StyleMode::None),
            "fixed" => Ok(StyleMode::Fixed),
            "remember" => Ok(StyleMode::Remember),
            "follow" => Ok(StyleMode::Follow),
            _ => Err(ModelError::UnknownValue {
                kind: "StyleMode",
                input: value.to_string(),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::StyleMode;
    use std::str::FromStr;

    #[test]
    fn mode_round_trips_through_strings() {
        for mode in [StyleMode::None, StyleMode::Fixed, StyleMode::Remember, StyleMode::Follow] {
            assert_eq!(StyleMode::from_str(&mode.to_string()), Ok(mode));
        }
    }

    #[test]
    fn rejects_unknown_modes() {
        assert!(StyleMode::from_str("auto").is_err());
    }
}
