use theme_manager_model::ApplyReport;
use theme_manager_model::EffectiveMode;

/// The volatile outcome of the last apply: the resolved mode and the
/// per-provider report.
///
/// Volatile - `state.json` restores only `PersistedState` (the
/// convergence re-apply lands in Phase 8.3).
#[derive(Default)]
pub(crate) struct Rollout {
    /// The resolved mode of the last apply.
    pub(crate) effective_mode: EffectiveMode,
    /// The most recent apply report.
    pub(crate) report: Option<ApplyReport>,
}

impl Rollout {
    /// Records an apply's outcome.
    pub(crate) fn record(&mut self, effective_mode: EffectiveMode, report: ApplyReport) {
        self.effective_mode = effective_mode;
        self.report = Some(report);
    }
}
