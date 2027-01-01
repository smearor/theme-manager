//! The `hyprland-ctld` keyword-batch channel (`general:col.*`,
//! `decoration:*`, `misc:*`) - stubbed until Phase 5 lands the
//! `hyprland-ctl-client` integration.

use std::future::Future;
use std::pin::Pin;
use theme_manager_model::ApplyContext;
use theme_manager_model::PlannedApply;
use theme_manager_model::ProviderName;
use theme_manager_model::ProviderReport;
use theme_manager_model::ProviderStatus;
use theme_manager_model::ThemeProvider;

/// `hyprland-ctld` provider - `available` defaults to `true`; the
/// stub's `apply` reports `Unavailable` with the phase note until
/// Phase 5 implements the keyword batch.
pub struct HyprlandProvider;

impl ThemeProvider for HyprlandProvider {
    fn name(&self) -> ProviderName {
        ProviderName::Hyprland
    }

    fn apply<'a>(&'a self, step: &'a PlannedApply, _context: &'a ApplyContext) -> Pin<Box<dyn Future<Output = ProviderReport> + Send + 'a>> {
        Box::pin(async move {
            ProviderReport {
                provider: step.provider,
                status: ProviderStatus::Unavailable,
                detail: "hyprland provider lands in phase 5".to_string(),
            }
        })
    }
}
