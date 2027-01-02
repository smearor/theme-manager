//! `theme-manager-mcp`: the MCP interface of `theme-managerd`.
//!
//! Tools cover every `ThemeCommand` mutation plus theme/snapshot
//! reads; resources under `theme://` expose the daemon's config
//! files read-only - mutations go exclusively through tools.
//!
//! [`serve_stdio`] speaks MCP on stdin/stdout; [`serve_http`] and
//! [`spawn_http`] serve the streamable-HTTP transport on `/mcp`
//! under `Authorization: Bearer` (the daemon's `AuthToken`). The
//! daemon-side [`McpInterface`] adapts both to
//! [`spawn_interface`](smearor_commons_daemon::spawn_interface).

mod mcp_interface;
mod resources;
mod serve;
mod server;
mod tool_args;

pub use mcp_interface::McpInterface;
pub use resources::ThemeResources;
pub use serve::serve_http;
pub use serve::serve_stdio;
pub use serve::spawn_http;
pub use server::ThemeManagerMcp;
