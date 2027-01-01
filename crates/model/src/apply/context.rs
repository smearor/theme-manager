use crate::EffectiveMode;
use crate::ThemeTarget;
use serde::Deserialize;
use serde::Serialize;
use std::time::Duration;

/// The ambient facts providers need while applying a plan step:
/// resolved mode, the participating targets, and the per-call
/// timeout so a hanging daemon cannot stall the rollout (§17.5.3).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplyContext {
    /// The resolved dark/light choice.
    pub effective_mode: EffectiveMode,
    /// Targets with their modes and overrides.
    pub targets: Vec<ThemeTarget>,
    /// Per-provider-call timeout (default ~2 s).
    pub provider_timeout: Duration,
}

impl ApplyContext {
    /// The per-provider-call timeout the runtime injects when the
    /// config does not override it (§17.5.3).
    pub const DEFAULT_PROVIDER_TIMEOUT: Duration = Duration::from_secs(2);
}
