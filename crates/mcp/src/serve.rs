//! Transports for [`ThemeManagerMcp`]: stdio, streamable HTTP and a
//! dedicated-thread spawn for runtimes that are not tokio.

use crate::resources::ThemeResources;
use crate::server::ThemeManagerMcp;
use axum::Router;
use axum::middleware;
use rmcp::ServiceExt;
use rmcp::transport::stdio;
use rmcp::transport::streamable_http_server::StreamableHttpServerConfig;
use rmcp::transport::streamable_http_server::StreamableHttpService;
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use smearor_commons_daemon::InterfaceAuth;
use smearor_commons_daemon::bearer_auth;
use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use theme_manager_runtime::ThemeManagerHandle;
use tracing::error;
use tracing::info;

/// Serves MCP on stdin/stdout until the client disconnects.
///
/// Only usable when the daemon does not write other output to stdout.
pub async fn serve_stdio(handle: ThemeManagerHandle, auth: InterfaceAuth, resources: ThemeResources) -> io::Result<()> {
    let service = ThemeManagerMcp::new(handle, auth, resources).serve(stdio()).await.map_err(io::Error::other)?;
    service.waiting().await.map_err(io::Error::other)?;
    Ok(())
}

/// Serves the MCP streamable-HTTP endpoint on `/mcp` under
/// `Authorization: Bearer` - open access only while the daemon runs
/// without a token.
pub async fn serve_http(handle: ThemeManagerHandle, addr: SocketAddr, auth: InterfaceAuth, resources: ThemeResources) -> io::Result<()> {
    // The default host allowlist is localhost-only - LAN deployments
    // must allow their own bound address (both `host` and `host:port`
    // forms, the check normalizes against the authority).
    let mut allowed_hosts = vec![
        "localhost".to_string(),
        "127.0.0.1".to_string(),
        "::1".to_string(),
        addr.ip().to_string(),
        addr.to_string(),
    ];
    // A wildcard bind accepts every interface - clients dial the LAN
    // address, so the `Host` check must list the local IPs too.
    if addr.ip().is_unspecified() {
        allowed_hosts.extend(local_interface_hosts(addr.port()));
    }
    let mcp_auth = auth.clone();
    let service = StreamableHttpService::new(
        move || Ok(ThemeManagerMcp::new(handle.clone(), auth.clone(), resources.clone())),
        Arc::new(LocalSessionManager::default()),
        StreamableHttpServerConfig::default().with_allowed_hosts(allowed_hosts),
    );
    let app = Router::new()
        .route_service("/mcp", service)
        .route_layer(middleware::from_fn_with_state(mcp_auth, bearer_auth));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    info!(%addr, "MCP endpoint listening");
    axum::serve(listener, app).await
}

/// Spawns the MCP HTTP endpoint on a dedicated thread with its own tokio
/// runtime, keeping the caller's synchronous loop untouched.
pub fn spawn_http(handle: ThemeManagerHandle, addr: SocketAddr, auth: InterfaceAuth, resources: ThemeResources) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || match tokio::runtime::Runtime::new() {
        Ok(runtime) => {
            if let Err(err) = runtime.block_on(serve_http(handle, addr, auth, resources)) {
                error!(%err, "MCP server failed");
            }
        }
        Err(err) => error!(%err, "failed to start MCP runtime"),
    })
}

/// Every non-loopback local interface address, each as bare IP and
/// `IP:port` (bracketed for IPv6 authorities). Needed when the
/// listener binds a wildcard address: the rmcp `Host` check compares
/// against the authority clients dial - the LAN IP, not `0.0.0.0`.
fn local_interface_hosts(port: u16) -> Vec<String> {
    let mut hosts = Vec::new();
    let Ok(ifaddrs) = nix::ifaddrs::getifaddrs() else {
        return hosts;
    };
    for ifaddr in ifaddrs {
        let Some(address) = ifaddr.address else {
            continue;
        };
        if let Some(ipv4) = address.as_sockaddr_in() {
            let ip = ipv4.ip();
            if !ip.is_loopback() {
                hosts.push(ip.to_string());
                hosts.push(format!("{ip}:{port}"));
            }
        } else if let Some(ipv6) = address.as_sockaddr_in6() {
            let ip = ipv6.ip();
            if !ip.is_loopback() {
                hosts.push(ip.to_string());
                hosts.push(format!("[{ip}]:{port}"));
            }
        }
    }
    hosts
}
