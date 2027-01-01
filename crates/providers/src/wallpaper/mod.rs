//! The `wallpaperd` object-activation channel (scene/playlist/item),
//! stubbed until Phase 5 lands the `wallpaper-engine-client`
//! integration.

use std::future::Future;
use std::pin::Pin;
use theme_manager_model::ApplyContext;
use theme_manager_model::PlannedApply;
use theme_manager_model::ProviderName;
use theme_manager_model::ProviderReport;
use theme_manager_model::ProviderStatus;
use theme_manager_model::ThemeProvider;

/// `wallpaperd` provider - `available` defaults to `true`; the
/// stub's `apply` reports `Unavailable` with the phase note until
/// Phase 5 implements the object activation.
pub struct WallpaperProvider;

impl ThemeProvider for WallpaperProvider {
    fn name(&self) -> ProviderName {
        ProviderName::Wallpaper
    }

    fn apply<'a>(&'a self, step: &'a PlannedApply, _context: &'a ApplyContext) -> Pin<Box<dyn Future<Output = ProviderReport> + Send + 'a>> {
        Box::pin(async move {
            ProviderReport {
                provider: step.provider,
                status: ProviderStatus::Unavailable,
                detail: "wallpaper provider lands in phase 5".to_string(),
            }
        })
    }
}
