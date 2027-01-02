//! `EffectiveModeWire` - the `EffectiveMode` enum's wire shape -
//! the model enum serializes lowercase, the schema speaks
//! `SCREAMING_SNAKE_CASE`.

use serde::Deserialize;
use serde::Serialize;
use theme_manager_model::EffectiveMode;
use theme_manager_model::schema;

/// Wire decode for `EffectiveMode` (`DARK`/`LIGHT`).
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum EffectiveModeWire {
    /// The dark sets are applied.
    Dark,
    /// The light sets are applied.
    Light,
}

impl From<EffectiveModeWire> for EffectiveMode {
    fn from(wire: EffectiveModeWire) -> Self {
        match wire {
            EffectiveModeWire::Dark => EffectiveMode::Dark,
            EffectiveModeWire::Light => EffectiveMode::Light,
        }
    }
}

impl cynic::Enum for EffectiveModeWire {
    type SchemaType = schema::EffectiveMode;
}

cynic::impl_coercions!(EffectiveModeWire, schema::EffectiveMode);
