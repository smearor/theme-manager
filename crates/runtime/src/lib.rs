//! # theme-manager-runtime
//!
//! The single command path of the `theme-managerd` daemon.
//!
//! [`ThemeManagerRuntime`] owns the [`theme_manager_engine::Engine`]
//! task; every mutation - interface command, portal scheme feed,
//! wallpaper hint - enters as a [`theme_manager_model::ThemeCommand`]
//! on the same channel and produces
//! [`theme_manager_model::DomainEvent`]s (broadcast) plus
//! [`theme_manager_model::ThemeSnapshot`]s (watch). Interface parity
//! is guaranteed by construction.
//!
//! The channel plumbing is the generic
//! [`smearor_commons_daemon::RuntimeHub`]/[`RuntimeHandle`](smearor_commons_daemon::RuntimeHandle)
//! pattern (`tokio` feature); the command channel carries
//! [`ThemeManagerEnvelope`]s so a command's ack correlates its
//! confirmation. [`ThemeManagerHandle`] is a thin wrapper over the
//! shared handle. [`Confirmed`]/[`DispatchError`] are domain aliases
//! of the shared generic types.
//!
//! Unlike `wallpaperd` the loop is purely event-driven - no tick arm;
//! the follow-debounce timer lands in Phase 6 as a `sleep_until`
//! select arm.
//!
//! ```text
//! ThemeCommand ──► commands (mpsc) ──► Engine::apply
//!                                       │
//!                ┌──────────────────────┤
//!                ▼                      ▼
//!        events (broadcast)     snapshot (watch)
//! ```

mod envelope;
mod theme_manager_handle;
mod theme_manager_runtime;

pub use envelope::ThemeManagerEnvelope;
pub use theme_manager_handle::ThemeManagerHandle;
pub use theme_manager_runtime::ThemeManagerRuntime;

use theme_manager_engine::EngineError;
use theme_manager_model::DomainEvent;
use theme_manager_model::ThemeSnapshot;

/// Result of [`ThemeManagerHandle::send_confirmed`]: the first event
/// matching the caller's predicate - `None` when the command applied
/// without emitting (e.g. `PortalColorSchemeChanged`,
/// `ClearTargetOverrides`) - plus the post-application snapshot.
pub type Confirmed = smearor_commons_daemon::Confirmed<Option<DomainEvent>, ThemeSnapshot>;

/// Failure of [`ThemeManagerHandle::send_confirmed`].
pub type DispatchError = smearor_commons_daemon::DispatchError<EngineError>;
