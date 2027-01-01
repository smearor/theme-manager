use crate::DualMode;
use crate::StyleSet;

/// The `style` fragment of a theme: a [`DualMode`] of [`StyleSet`]s -
/// named colors, palette and optional stylesheet per effective mode.
pub type StyleFragment = DualMode<StyleSet>;
