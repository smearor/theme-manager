//! MCP server surface - `theme_manager_mcp` holds the type,
//! `tools/` the per-topic `#[tool_router]` impls, `handler` the
//! `ServerHandler` impl and `applied` the tool-output projection.

mod applied;
mod handler;
mod theme_manager_mcp;
mod tools;

pub use theme_manager_mcp::ThemeManagerMcp;
