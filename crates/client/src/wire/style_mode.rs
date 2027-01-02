//! `StyleModeWire` - the `StyleMode` enum's wire shape, carrying
//! the schema enum in both directions (selection output and the
//! `setTargetMode` variable) - `smearor_theme_model::StyleMode`
//! itself cannot carry cynic impls here (orphan rule).

use serde::Deserialize;
use serde::Serialize;
use theme_manager_model::StyleMode;
use theme_manager_model::schema;

/// Wire shape for `StyleMode` - `SCREAMING_SNAKE_CASE` on the
/// GraphQL wire, unlike the model's lowercase serde vocabulary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum StyleModeWire {
    /// Never styled.
    None,
    /// Theme applies; manual writes stay until the next apply.
    Fixed,
    /// Like `fixed`; the daemon persists the last rollout.
    Remember,
    /// Like `remember`; wallpaper hints derive styles too.
    Follow,
}

impl From<StyleModeWire> for StyleMode {
    fn from(wire: StyleModeWire) -> Self {
        match wire {
            StyleModeWire::None => StyleMode::None,
            StyleModeWire::Fixed => StyleMode::Fixed,
            StyleModeWire::Remember => StyleMode::Remember,
            StyleModeWire::Follow => StyleMode::Follow,
        }
    }
}

impl From<StyleMode> for StyleModeWire {
    fn from(mode: StyleMode) -> Self {
        match mode {
            StyleMode::None => StyleModeWire::None,
            StyleMode::Fixed => StyleModeWire::Fixed,
            StyleMode::Remember => StyleModeWire::Remember,
            StyleMode::Follow => StyleModeWire::Follow,
        }
    }
}

impl cynic::Enum for StyleModeWire {
    type SchemaType = schema::StyleMode;
}

impl schema::variable::Variable for StyleModeWire {
    const TYPE: cynic::variables::VariableType = cynic::variables::VariableType::Named("StyleMode");
}

cynic::impl_coercions!(StyleModeWire, schema::StyleMode);
