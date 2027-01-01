//! `DbusInterface` - the [`DaemonInterface`] adapter packaging
//! `handle` + well-known name for [`spawn_interface`].

use smearor_commons_daemon::BusName;
use smearor_commons_daemon::DaemonInterface;
use theme_manager_runtime::ThemeManagerHandle;
use zbus::Error;

/// The D-Bus `DaemonInterface`: carries the runtime handle and the
/// well-known name [`crate::serve`] requests on the session bus.
pub struct DbusInterface {
    handle: ThemeManagerHandle,
    bus_name: BusName,
}

impl DbusInterface {
    /// Wraps the runtime handle and the well-known name to request.
    pub fn new(handle: ThemeManagerHandle, bus_name: BusName) -> Self {
        Self { handle, bus_name }
    }
}

impl DaemonInterface for DbusInterface {
    fn name(&self) -> &'static str {
        "D-Bus"
    }

    type Error = Error;

    async fn serve(self) -> Result<(), Self::Error> {
        crate::serve::serve(self.handle, &self.bus_name).await
    }
}
