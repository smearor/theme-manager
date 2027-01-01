//! The object serving `io.smearor.ThemeManager1` at
//! [`crate::OBJECT_PATH`] - a thin holder for the
//! [`ThemeManagerHandle`]; the `#[interface]` impl lives in
//! [`crate::interface`].

use theme_manager_runtime::ThemeManagerHandle;

/// D-Bus object exposing theme control on `io.smearor.ThemeManager1`.
///
/// Stateless beyond the handle - every method dispatches a confirmed
/// `ThemeCommand` or reads the snapshot.
pub struct ThemeManagerService {
    /// Cloneable runtime handle used to read the snapshot and dispatch
    /// commands.
    handle: ThemeManagerHandle,
}

impl ThemeManagerService {
    /// Creates the service object bound to the engine runtime.
    pub fn new(handle: ThemeManagerHandle) -> Self {
        Self { handle }
    }

    /// Cloneable runtime handle used to read the snapshot and dispatch
    /// commands.
    pub fn handle(&self) -> &ThemeManagerHandle {
        &self.handle
    }
}
