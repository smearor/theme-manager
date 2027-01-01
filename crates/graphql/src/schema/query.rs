use async_graphql::Context;
use async_graphql::Object;
use async_graphql::Result;
use theme_manager_model::ThemeInfo;
use theme_manager_model::ThemeName;
use theme_manager_model::ThemeSnapshot;
use theme_manager_runtime::ThemeManagerHandle;

/// Read access to the theme state.
///
/// All fields project the runtime's latest [`ThemeSnapshot`] - they
/// never block on the engine.
pub struct QueryRoot;

#[Object]
impl QueryRoot {
    /// All configured themes as display projections.
    async fn themes(&self, ctx: &Context<'_>) -> Result<Vec<ThemeInfo>> {
        Ok(ctx.data::<ThemeManagerHandle>()?.snapshot().themes)
    }

    /// The theme `name` - `null` when it is not configured.
    async fn theme(&self, ctx: &Context<'_>, name: ThemeName) -> Result<Option<ThemeInfo>> {
        Ok(ctx.data::<ThemeManagerHandle>()?.snapshot().themes.into_iter().find(|info| info.name == name))
    }

    /// The complete state projection: themes, current theme, effective
    /// mode, follow switch, target participation and the last rollout.
    async fn snapshot(&self, ctx: &Context<'_>) -> Result<ThemeSnapshot> {
        Ok(ctx.data::<ThemeManagerHandle>()?.snapshot())
    }

    /// The currently applied theme's info - `null` when none has been
    /// applied yet.
    async fn current(&self, ctx: &Context<'_>) -> Result<Option<ThemeInfo>> {
        let snapshot = ctx.data::<ThemeManagerHandle>()?.snapshot();
        Ok(snapshot.themes.into_iter().find(|info| Some(&info.name) == snapshot.current_theme.as_ref()))
    }
}
