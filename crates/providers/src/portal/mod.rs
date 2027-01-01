//! The xdg-desktop-portal `color-scheme` channel (global dark/light
//! incl. Flatpak/Qt reach) - stubbed until Phase 8 lands the
//! `ashpd` integration.

use std::future::Future;
use std::pin::Pin;
use theme_manager_model::ApplyContext;
use theme_manager_model::PlannedApply;
use theme_manager_model::ProviderName;
use theme_manager_model::ProviderReport;
use theme_manager_model::ProviderStatus;
use theme_manager_model::ThemeProvider;

/// Portal provider - `available` defaults to `true`; the stub's
/// `apply` reports `Unavailable` with the phase note until
/// Phase 8 implements the `color-scheme` write.
pub struct PortalProvider;

impl ThemeProvider for PortalProvider {
    fn name(&self) -> ProviderName {
        ProviderName::Portal
    }

    fn apply<'a>(&'a self, step: &'a PlannedApply, _context: &'a ApplyContext) -> Pin<Box<dyn Future<Output = ProviderReport> + Send + 'a>> {
        Box::pin(async move {
            ProviderReport {
                provider: step.provider,
                status: ProviderStatus::Unavailable,
                detail: "portal provider lands in phase 8".to_string(),
            }
        })
    }
}
