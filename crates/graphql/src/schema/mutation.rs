use async_graphql::Context;
use async_graphql::Object;
use async_graphql::Result;
use theme_manager_model::ApplyPlan;
use theme_manager_model::DomainEvent;
use theme_manager_model::Label;
use theme_manager_model::StyleMode;
use theme_manager_model::ThemeCommand;
use theme_manager_model::ThemeName;
use theme_manager_runtime::ThemeManagerHandle;

use crate::GraphqlError;
use crate::api::Applied;
use crate::api::dispatch;

/// Control operations forwarded to the engine runtime.
///
/// Every field runs through `send_confirmed`: it resolves only after
/// the engine applied the command - carrying the confirming event and
/// the settled snapshot - or surfaces the rejection as a GraphQL
/// error. `setTheme` in particular waits for `ThemeApplied`: the
/// complete provider rollout, not the early `ThemeChanged`.
pub struct MutationRoot;

#[Object]
impl MutationRoot {
    /// Applies theme `name`: flips the persisted selection, executes
    /// all provider steps and resolves once `ThemeApplied` reports the
    /// rollout.
    async fn set_theme(&self, ctx: &Context<'_>, name: ThemeName) -> Result<Applied> {
        let handle = ctx.data::<ThemeManagerHandle>()?;
        handle
            .apply_theme(name)
            .await
            .map(Applied::from)
            .map_err(|error| GraphqlError::from(error).into_error())
    }

    /// Computes theme `name`'s `ApplyPlan` without applying it - the
    /// resolved fragments and provider steps a `setTheme` would run.
    async fn preview_theme(&self, ctx: &Context<'_>, name: ThemeName) -> Result<ApplyPlan> {
        let handle = ctx.data::<ThemeManagerHandle>()?;
        let matches = {
            let name = name.clone();
            move |event: &DomainEvent| matches!(event, DomainEvent::ThemePreviewed { theme, .. } if theme == &name)
        };
        let confirmed = handle
            .send_confirmed(ThemeCommand::PreviewTheme { name }, matches)
            .await
            .map_err(|error| GraphqlError::from(error).into_error())?;
        match confirmed.event {
            Some(DomainEvent::ThemePreviewed { plan, .. }) => Ok(plan),
            _ => Err(GraphqlError::EngineRejected("preview produced no plan".to_string()).into_error()),
        }
    }

    /// Sets target `target`'s participation `mode` - confirmed on the
    /// matching `TargetModeChanged`.
    async fn set_target_mode(&self, ctx: &Context<'_>, target: Label, mode: StyleMode) -> Result<Applied> {
        let handle = ctx.data::<ThemeManagerHandle>()?;
        let matches = {
            let target = target.clone();
            move |event: &DomainEvent| matches!(event, DomainEvent::TargetModeChanged { target: changed, .. } if changed == &target)
        };
        dispatch(handle, ThemeCommand::SetTargetMode { target, mode }, matches)
            .await
            .map_err(GraphqlError::into_error)
    }

    /// Switches the follow pipeline globally - confirmed on
    /// `FollowToggled`.
    async fn set_follow_enabled(&self, ctx: &Context<'_>, enabled: bool) -> Result<Applied> {
        let handle = ctx.data::<ThemeManagerHandle>()?;
        let matches = move |event: &DomainEvent| matches!(event, DomainEvent::FollowToggled { enabled: state } if *state == enabled);
        dispatch(handle, ThemeCommand::SetFollowEnabled { enabled }, matches)
            .await
            .map_err(GraphqlError::into_error)
    }

    /// Clears target `target`'s permanent named-color overrides.
    /// Emits no event - the ack is the confirmation and the returned
    /// snapshot carries the cleared overrides.
    async fn clear_target_overrides(&self, ctx: &Context<'_>, target: Label) -> Result<Applied> {
        let handle = ctx.data::<ThemeManagerHandle>()?;
        dispatch(handle, ThemeCommand::ClearTargetOverrides { target }, |_| false)
            .await
            .map_err(GraphqlError::into_error)
    }

    /// Reloads `config.toml` and `themes.toml` - confirmed on
    /// `ConfigReloaded`.
    async fn reload(&self, ctx: &Context<'_>) -> Result<Applied> {
        let handle = ctx.data::<ThemeManagerHandle>()?;
        handle.reload().await.map(Applied::from).map_err(|error| GraphqlError::from(error).into_error())
    }
}
