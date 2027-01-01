use smearor_commons_daemon::CommandEnvelope;
use theme_manager_engine::EngineError;
use theme_manager_model::ThemeCommand;

/// The unit the command channel carries: a [`ThemeCommand`] plus its
/// one-shot acknowledgement, resolved by the runtime right after
/// applying and publishing (`Ok(())` on acceptance,
/// `Err(EngineError)` on rejection).
pub type ThemeManagerEnvelope = CommandEnvelope<ThemeCommand, Result<(), EngineError>>;
