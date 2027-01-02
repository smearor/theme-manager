//! Target tools - `theme_set_target_mode`,
//! `theme_clear_target_overrides`.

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
use crate::tool_args::ClearTargetOverridesArgs;
use crate::tool_args::SetTargetModeArgs;

/// Participation-mode tools for style targets.
#[tool_router(router = target_router, vis = "pub(crate)")]
impl ThemeManagerMcp {
    /// Sets one target's participation mode - confirmed on the
    /// matching `TargetModeChanged`.
    #[tool(description = "Set a style target's StyleMode (none/fixed/remember/follow) - controls participation and persistence.")]
    pub(crate) async fn theme_set_target_mode(&self, Parameters(args): Parameters<SetTargetModeArgs>) -> Result<CallToolResult, ErrorData> {
        self.check_policy()?;
        let matches = {
            let target = args.target.clone();
            move |event: &DomainEvent| matches!(event, DomainEvent::TargetModeChanged { target: changed, .. } if changed == &target)
        };
        let confirmed = self
            .handle
            .send_confirmed(
                ThemeCommand::SetTargetMode {
                    target: args.target,
                    mode: args.mode,
                },
                matches,
            )
            .await
            .map_err(dispatch_error)?;
        Ok(CallToolResult::success(vec![ContentBlock::text(json_pretty(&Applied::from(confirmed))?)]))
    }

    /// Clears a target's permanent named-color overrides - emits no
    /// event; the returned snapshot carries the cleared overrides.
    #[tool(description = "Clear a style target's permanently remembered named-color overrides.")]
    pub(crate) async fn theme_clear_target_overrides(&self, Parameters(args): Parameters<ClearTargetOverridesArgs>) -> Result<CallToolResult, ErrorData> {
        self.check_policy()?;
        let confirmed = self
            .handle
            .send_confirmed(ThemeCommand::ClearTargetOverrides { target: args.target }, |_| false)
            .await
            .map_err(dispatch_error)?;
        Ok(CallToolResult::success(vec![ContentBlock::text(json_pretty(&Applied::from(confirmed))?)]))
    }
}
