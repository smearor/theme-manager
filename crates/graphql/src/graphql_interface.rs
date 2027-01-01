//! `GraphqlInterface` - the [`DaemonInterface`] adapter packaging
//! `handle` + listen address + auth for [`spawn_interface`].

use smearor_commons_daemon::DaemonInterface;
use std::io::Error;
use std::net::SocketAddr;
use theme_manager_runtime::ThemeManagerHandle;

use crate::api::InterfaceAuth;

/// The GraphQL `DaemonInterface`: carries the runtime handle, the
/// listen address and the interface auth [`crate::serve`] binds.
pub struct GraphqlInterface {
    handle: ThemeManagerHandle,
    addr: SocketAddr,
    auth: InterfaceAuth,
}

impl GraphqlInterface {
    /// Wraps the runtime handle, listen address and auth token.
    pub fn new(handle: ThemeManagerHandle, addr: SocketAddr, auth: InterfaceAuth) -> Self {
        Self { handle, addr, auth }
    }
}

impl DaemonInterface for GraphqlInterface {
    fn name(&self) -> &'static str {
        "GraphQL"
    }

    type Error = Error;

    async fn serve(self) -> Result<(), Self::Error> {
        crate::serve::serve(self.handle, self.addr, self.auth).await
    }
}
