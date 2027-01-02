//! Engine tools - `theme_set_follow`, `theme_reload`.

use rmcp::ErrorData;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::model::ContentBlock;
use rmcp::tool;
use rmcp::tool_router;
use theme_manager_model::DomainEvent;
use theme_manager_model::ThemeCommand;

use crate::server::applied::Applied;
use crate::server::theme_manager_mcp::ThemeManagerMcp;
use crate::server::theme_manager_mcp::dispatch_error;
use crate::server::tools::json_pretty;
use crate::tool_args::SetFollowArgs;

/// Global engine switch tools.
#[tool_router(router = engine_router, vis = "pub(crate)")]
impl ThemeManagerMcp {
    /// Switches the follow pipeline globally - confirmed on
    /// `FollowToggled`.
    #[tool(description = "Enable or disable the wallpaper-hint follow pipeline globally.")]
    pub(crate) async fn theme_set_follow(&self, Parameters(args): Parameters<SetFollowArgs>) -> Result<CallToolResult, ErrorData> {
        self.check_policy()?;
        let enabled = args.enabled;
        let confirmed = self
            .handle
            .send_confirmed(
                ThemeCommand::SetFollowEnabled { enabled },
                move |event| matches!(event, DomainEvent::FollowToggled { enabled: state } if *state == enabled),
            )
            .await
            .map_err(dispatch_error)?;
        Ok(CallToolResult::success(vec![ContentBlock::text(json_pretty(&Applied::from(confirmed))?)]))
    }

    /// Reloads `config.toml` and `themes.toml` - confirmed on
    /// `ConfigReloaded`.
    #[tool(description = "Reload config.toml and themes.toml from disk.")]
    pub(crate) async fn theme_reload(&self) -> Result<CallToolResult, ErrorData> {
        self.check_policy()?;
        let confirmed = self.handle.reload().await.map_err(dispatch_error)?;
        Ok(CallToolResult::success(vec![ContentBlock::text(json_pretty(&Applied::from(confirmed))?)]))
    }
}
