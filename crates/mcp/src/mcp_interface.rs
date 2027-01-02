//! `McpInterface` - the [`DaemonInterface`] adapter packaging
//! `handle` + listen address + auth + the `theme://` resources for
//! [`spawn_interface`].

use smearor_commons_daemon::DaemonInterface;
use smearor_commons_daemon::InterfaceAuth;
use std::io::Error;
use std::net::SocketAddr;
use theme_manager_runtime::ThemeManagerHandle;

use crate::resources::ThemeResources;

/// The MCP `DaemonInterface`: carries the runtime handle, the
/// listen address, the interface auth [`crate::serve`] enforces and
/// the `theme://` resources.
pub struct McpInterface {
    handle: ThemeManagerHandle,
    addr: SocketAddr,
    auth: InterfaceAuth,
    resources: ThemeResources,
}

impl McpInterface {
    /// Wraps the runtime handle, listen address, auth and resources.
    pub fn new(handle: ThemeManagerHandle, addr: SocketAddr, auth: InterfaceAuth, resources: ThemeResources) -> Self {
        Self { handle, addr, auth, resources }
    }
}

impl DaemonInterface for McpInterface {
    fn name(&self) -> &'static str {
        "MCP"
    }

    type Error = Error;

    async fn serve(self) -> Result<(), Self::Error> {
        crate::serve::serve_http(self.handle, self.addr, self.auth, self.resources).await
    }
}
