//! The `crates/providers` home of every [`ThemeProvider`]
//! implementation (§3): the runtime's `ProviderRegistry` executes
//! the `ApplyPlan` the engine builds - one step per provider
//! fragment, reports aggregated into the `ApplyReport`.
//!
//! Implemented channels:
//!
//! - [`StyleProvider`] - the `io.smearor.Style1` rollout through the
//!   process-manager GraphQL client (Phase 2).
//!
//! Stubbed channels report `ProviderStatus::Unavailable` until their
//! phase lands: [`HyprlandProvider`] (Phase 5),
//! [`WallpaperProvider`] (Phase 5), [`PortalProvider`] (Phase 8).

mod hyprland;
mod portal;
mod registry;
mod style;
mod wallpaper;

pub use hyprland::HyprlandProvider;
pub use portal::PortalProvider;
pub use registry::ProviderRegistry;
pub use style::StyleProvider;
pub use wallpaper::WallpaperProvider;
