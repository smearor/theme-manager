use crate::ApplyContext;
use crate::PlannedApply;
use crate::ProviderReport;
use std::future::Future;
use std::pin::Pin;

/// A theming channel that applies a resolved fragment to its
/// infrastructure (§3). Implementations live in `crates/providers`;
/// the trait stays in `model` so the core remains pure `std`.
///
/// Async-dyn without an extra crate: futures are `Pin<Box<dyn
/// Future>>`, so `Send + Sync` registries work (Phase 2.3).
pub trait ThemeProvider: Send + Sync {
    /// Stable provider name (`"style"`, `"hyprland"`, `"wallpaper"`,
    /// `"portal"`, ...).
    fn name(&self) -> &'static str;

    /// Whether the channel is currently reachable (daemon runs /
    /// interface answers). `false` → the step is skipped with
    /// `ProviderStatus::Unavailable`, never an error.
    fn available<'a>(&'a self) -> Pin<Box<dyn Future<Output = bool> + Send + 'a>>;

    /// Applies the resolved step and returns its report. Failures
    /// stay inside the report (`ProviderStatus::Failed`) - one bad
    /// channel never aborts the rollout.
    fn apply<'a>(&'a self, step: &'a PlannedApply, context: &'a ApplyContext) -> Pin<Box<dyn Future<Output = ProviderReport> + Send + 'a>>;
}
