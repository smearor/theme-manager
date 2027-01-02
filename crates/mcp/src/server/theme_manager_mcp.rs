//! `ThemeManagerMcp` - the MCP server type bridging the
//! [`ThemeManagerHandle`] to tools and resources.

use rmcp::ErrorData;
use smearor_commons_daemon::InterfaceAuth;
use smearor_commons_daemon::PolicyError;
use theme_manager_engine::EngineError;
use theme_manager_runtime::DispatchError;
use theme_manager_runtime::ThemeManagerHandle;

use crate::resources::ThemeResources;

/// MCP server bridging the [`ThemeManagerHandle`] to tools and
/// resources. The tool impls live in `crate::server::tools` topic
/// modules; each contributes a named `#[tool_router]` merged in
/// `handler.rs`.
#[derive(Clone)]
pub struct ThemeManagerMcp {
    /// Runtime handle shared by all topic tool impls.
    pub(crate) handle: ThemeManagerHandle,
    /// Mutation policy shared by all transports - `security.
    /// remote_mutation` applies to stdio and HTTP alike.
    pub(crate) auth: InterfaceAuth,
    /// The `theme://` resources (`config.toml`/`themes.toml`).
    pub(crate) resources: ThemeResources,
}

impl ThemeManagerMcp {
    /// Creates the MCP server for the given runtime handle.
    pub fn new(handle: ThemeManagerHandle, auth: InterfaceAuth, resources: ThemeResources) -> Self {
        Self { handle, auth, resources }
    }

    /// Rejects mutations under `security.remote_mutation = "off"`.
    pub(crate) fn check_policy(&self) -> Result<(), ErrorData> {
        self.auth.check_mutation().map_err(policy_error)
    }
}

/// Maps the shared mutation policy onto a protocol-level error.
fn policy_error(error: PolicyError) -> ErrorData {
    ErrorData::internal_error(error.to_string(), None)
}

/// Maps a confirmed-dispatch failure onto a protocol-level error:
/// caller-input rejections (`UnknownTheme`/`UnknownTarget`) become
/// `invalid_params`, channel/lifecycle failures `internal_error`.
pub(crate) fn dispatch_error(error: DispatchError) -> ErrorData {
    match error {
        DispatchError::Rejected(EngineError::UnknownTheme { theme }) => ErrorData::invalid_params(format!("unknown theme '{theme}'"), None),
        DispatchError::Rejected(EngineError::UnknownTarget { label }) => ErrorData::invalid_params(format!("unknown target '{label}'"), None),
        other => ErrorData::internal_error(other.to_string(), None),
    }
}
