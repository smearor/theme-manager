//! `theme-manager-engine` - the `theme-managerd` state machine:
//! config and themes loading/validation, the deterministic
//! `ApplyPlan` builder, `StyleMode`/`EffectiveMode` resolution and
//! remember-state persistence.
//!
//! Pure logic, no async, no I/O outside `std::fs` at load/persist
//! time - deterministic and unit-testable (§17.1.3). The contract:
//! `apply(command, now)` is the single mutation point; commands go
//! in, applied `DomainEvent`s come out, a rejected command yields
//! `EngineError` and emits nothing.

mod config;
mod engine;
mod error;
mod load;
mod migrate;
mod persistence;
mod registry;

pub use config::APP_NAME;
pub use config::CONFIG_FILE_NAME;
pub use config::Config;
pub use config::ConfigFile;
pub use config::SYSTEM_CONFIG_DIR;
pub use config::THEMES_FILE_NAME;
pub use config::ThemesFile;
pub use engine::Engine;
pub use error::EngineError;
pub use load::Load;
pub use migrate::MigrationReport;
pub use migrate::migrate_themes;
pub use persistence::PersistedState;
pub use persistence::STATE_FILE_NAME;
pub use registry::ThemeRegistry;
