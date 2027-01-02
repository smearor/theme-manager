//! Theme tools - `theme_list`, `theme_get`, `theme_set`,
//! `theme_preview`.

use rmcp::ErrorData;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::model::ContentBlock;
use rmcp::tool;
use rmcp::tool_router;
use theme_manager_model::DomainEvent;
use theme_manager_model::ThemeCommand;

use crate::server::theme_manager_mcp::ThemeManagerMcp;
use crate::server::theme_manager_mcp::dispatch_error;
use crate::server::tools::json_pretty;
use crate::tool_args::ThemeGetArgs;
use crate::tool_args::ThemeNameArgs;

/// Theme lifecycle tools.
#[tool_router(router = theme_router, vis = "pub(crate)")]
impl ThemeManagerMcp {
    /// Lists all configured themes as display projections.
    #[tool(description = "List all configured themes (name, description, mode, provider fragments).")]
    pub(crate) async fn theme_list(&self) -> Result<CallToolResult, ErrorData> {
        let themes = self.handle.snapshot().themes;
        Ok(CallToolResult::success(vec![ContentBlock::text(json_pretty(&themes)?)]))
    }

    /// Shows one theme's display projection - the current theme when
    /// `name` is omitted.
    #[tool(description = "Show a theme by name (display projection with fragment summary); omit `name` for the currently applied theme.")]
    pub(crate) async fn theme_get(&self, Parameters(args): Parameters<ThemeGetArgs>) -> Result<CallToolResult, ErrorData> {
        let snapshot = self.handle.snapshot();
        let name = args
            .name
            .as_ref()
            .or(snapshot.current_theme.as_ref())
            .ok_or_else(|| ErrorData::invalid_params("no theme applied and no `name` given", None))?;
        let info = snapshot
            .themes
            .into_iter()
            .find(|info| &info.name == name)
            .ok_or_else(|| ErrorData::invalid_params(format!("unknown theme '{name}'"), None))?;
        Ok(CallToolResult::success(vec![ContentBlock::text(json_pretty(&info)?)]))
    }

    /// Rolls a theme out over all providers - resolves once the
    /// rollout completed, carrying the aggregated `ApplyReport`.
    #[tool(description = "Apply a theme: flips the persisted selection, runs all provider steps and returns the ApplyReport.")]
    pub(crate) async fn theme_set(&self, Parameters(args): Parameters<ThemeNameArgs>) -> Result<CallToolResult, ErrorData> {
        self.check_policy()?;
        let confirmed = self.handle.apply_theme(args.name).await.map_err(dispatch_error)?;
        let Some(DomainEvent::ThemeApplied { report, .. }) = confirmed.event else {
            return Err(ErrorData::internal_error("apply produced no report", None));
        };
        Ok(CallToolResult::success(vec![ContentBlock::text(json_pretty(&report)?)]))
    }

    /// Computes a theme's `ApplyPlan` without applying it - the
    /// resolved fragments and provider steps a `theme_set` would run.
    #[tool(description = "Preview a theme's ApplyPlan without applying it (resolved fragments and provider steps).")]
    pub(crate) async fn theme_preview(&self, Parameters(args): Parameters<ThemeNameArgs>) -> Result<CallToolResult, ErrorData> {
        self.check_policy()?;
        let matches = {
            let name = args.name.clone();
            move |event: &DomainEvent| matches!(event, DomainEvent::ThemePreviewed { theme, .. } if theme == &name)
        };
        let confirmed = self
            .handle
            .send_confirmed(ThemeCommand::PreviewTheme { name: args.name }, matches)
            .await
            .map_err(dispatch_error)?;
        let Some(DomainEvent::ThemePreviewed { plan, .. }) = confirmed.event else {
            return Err(ErrorData::internal_error("preview produced no plan", None));
        };
        Ok(CallToolResult::success(vec![ContentBlock::text(json_pretty(&plan)?)]))
    }
}
