//! `ServerHandler` impl for [`ThemeManagerMcp`] - server info +
//! resource plumbing; the tool dispatch comes from the merged
//! `#[tool_router]`s.

use rmcp::ErrorData;
use rmcp::RoleServer;
use rmcp::ServerHandler;
use rmcp::model::ListResourcesResult;
use rmcp::model::PaginatedRequestParams;
use rmcp::model::ReadResourceRequestParams;
use rmcp::model::ReadResourceResponse;
use rmcp::model::ReadResourceResult;
use rmcp::model::ServerCapabilities;
use rmcp::model::ServerConfig;
use rmcp::service::RequestContext;
use rmcp::tool_handler;
use std::future::Future;

use rmcp::handler::server::router::tool::ToolRouter;

use super::theme_manager_mcp::ThemeManagerMcp;

impl ThemeManagerMcp {
    /// The merged router of all topic `#[tool_router]` impls.
    fn tool_router() -> ToolRouter<Self> {
        let mut router = Self::theme_router();
        router.merge(Self::target_router());
        router.merge(Self::engine_router());
        router
    }
}

#[tool_handler]
impl ServerHandler for ThemeManagerMcp {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().enable_resources().build()).with_instructions(
            "Theme manager daemon - tools apply and preview themes, \
             set target modes and the follow switch; theme:// resources \
             expose config.toml and themes.toml read-only.",
        )
    }

    fn list_resources(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<ListResourcesResult, ErrorData>> + Send + '_ {
        std::future::ready(Ok(ListResourcesResult::with_all_items(self.resources.list())))
    }

    fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<ReadResourceResponse, ErrorData>> + Send + '_ {
        std::future::ready(self.resources.read(&request.uri).map(|contents| ReadResourceResult::new(contents).into()))
    }
}
