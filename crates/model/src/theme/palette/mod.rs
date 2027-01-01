//! Palette types: the five `--theme-color-*` slots, their slot
//! definition and the wallpaper-derived `PaletteHint` (Phase 6).

mod hint;
#[allow(clippy::module_inception)]
mod palette;
mod slot;

pub use hint::PaletteHint;
pub use palette::ThemePalette;
pub use slot::ThemeColorSlot;
