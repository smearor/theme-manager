//! Per-topic `#[tool_router]` impls on [`ThemeManagerMcp`].

mod engine;
mod targets;
mod themes;

use rmcp::ErrorData;

/// Serializes a value to pretty JSON for tool output.
pub(crate) fn json_pretty<T: serde::Serialize + ?Sized>(value: &T) -> Result<String, ErrorData> {
    serde_json::to_string_pretty(value).map_err(|err| ErrorData::internal_error(format!("serialization failed: {err}"), None))
}
