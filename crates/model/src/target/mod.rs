mod label;
mod status;
#[allow(clippy::module_inception)]
mod target;

pub use label::Label;
pub use status::TargetStatus;
pub use target::ThemeTarget;

/// The canonical `StyleMode` lives in the Style1 contract crate
/// (Phase 2 migration - variant- and wire-identical to the Phase-1
/// local copy this re-export replaced).
pub use smearor_theme_model::StyleMode;
