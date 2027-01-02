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

#[cfg(test)]
mod tests {
    use super::super::ThemeManagerMcp;
    use crate::ThemeResources;
    use crate::tool_args::ThemeGetArgs;
    use crate::tool_args::ThemeNameArgs;
    use rmcp::handler::server::wrapper::Parameters;
    use rmcp::model::ContentBlock;
    use smearor_commons_daemon::InterfaceAuth;
    use smearor_commons_daemon::RemoteMutationPolicy;
    use std::collections::HashSet;
    use std::sync::atomic::AtomicU64;
    use std::sync::atomic::Ordering;
    use theme_manager_engine::ConfigFile;
    use theme_manager_engine::Engine;
    use theme_manager_engine::ThemeRegistry;
    use theme_manager_engine::ThemesFile;
    use theme_manager_model::ThemeName;
    use theme_manager_runtime::ThemeManagerRuntime;

    const HALLOWEEN: &str = r##"
[[themes]]
name = "Halloween"
mode = "dark"

[themes.style.dark]
named_colors = { accent_color = "#ff6b00" }
"##;

    static NEXT: AtomicU64 = AtomicU64::new(0);

    /// A `ThemeManagerMcp` wired to a freshly spawned runtime (no
    /// providers, no persistence).
    async fn running_mcp() -> (tokio::task::JoinHandle<()>, ThemeManagerMcp) {
        let registry = ThemeRegistry::new(toml::from_str::<ThemesFile>(HALLOWEEN).expect("themes parse").themes).expect("valid themes");
        let config = ConfigFile::default().into_config(None).expect("valid config");
        let state_path = std::env::temp_dir().join(format!("theme-manager-mcp-test-{}-{}.json", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        let (runtime, handle) = ThemeManagerRuntime::with_engine(Engine::new(config, registry, None, state_path));
        let task = runtime.spawn();
        (task, ThemeManagerMcp::new(handle, InterfaceAuth::open(), ThemeResources::default()))
    }

    /// The text payload of a tool result's first content block.
    fn text_of(result: &rmcp::model::CallToolResult) -> String {
        result
            .content
            .first()
            .and_then(ContentBlock::as_text)
            .map(|text| text.text.clone())
            .unwrap_or_default()
    }

    /// `theme_list` returns the registry's `ThemeInfo` projections.
    #[tokio::test]
    async fn theme_list_projects_registry() {
        let (_task, mcp) = running_mcp().await;
        let result = mcp.theme_list().await.expect("list");
        assert!(text_of(&result).contains("Halloween"));
    }

    /// `theme_get` without `name` resolves the current theme; with an
    /// unknown name it rejects as `invalid_params`.
    #[tokio::test]
    async fn theme_get_current_and_unknown() {
        let (_task, mcp) = running_mcp().await;
        // Nothing applied yet - the omitted-name lookup must fail.
        assert!(mcp.theme_get(Parameters(ThemeGetArgs { name: None })).await.is_err());
        mcp.theme_set(Parameters(ThemeNameArgs {
            name: ThemeName::new("Halloween").expect("name"),
        }))
        .await
        .expect("set");
        let current = mcp.theme_get(Parameters(ThemeGetArgs { name: None })).await.expect("current");
        assert!(text_of(&current).contains("Halloween"));
        let unknown = ThemeName::new("Nope").expect("name");
        let error = mcp.theme_get(Parameters(ThemeGetArgs { name: Some(unknown) })).await.expect_err("unknown");
        assert_eq!(error.code.0, rmcp::model::ErrorCode::INVALID_PARAMS.0);
    }

    /// `theme_set` confirms on `ThemeApplied` and returns the
    /// aggregated `ApplyReport` as pretty JSON.
    #[tokio::test]
    async fn theme_set_returns_apply_report() {
        let (_task, mcp) = running_mcp().await;
        let result = mcp
            .theme_set(Parameters(ThemeNameArgs {
                name: ThemeName::new("Halloween").expect("name"),
            }))
            .await
            .expect("set");
        let report: serde_json::Value = serde_json::from_str(&text_of(&result)).expect("report json");
        assert_eq!(report["theme"], "Halloween");
        assert!(mcp.handle.snapshot().current_theme.is_some());
    }

    /// `theme_preview` returns the `ApplyPlan` without flipping the
    /// selection.
    #[tokio::test]
    async fn theme_preview_does_not_apply() {
        let (_task, mcp) = running_mcp().await;
        let result = mcp
            .theme_preview(Parameters(ThemeNameArgs {
                name: ThemeName::new("Halloween").expect("name"),
            }))
            .await
            .expect("preview");
        let plan: serde_json::Value = serde_json::from_str(&text_of(&result)).expect("plan json");
        assert_eq!(plan["theme"], "Halloween");
        assert!(mcp.handle.snapshot().current_theme.is_none());
    }

    /// `theme_reload` confirms on `ConfigReloaded` - the tool returns
    /// the `Applied` projection (event + settled snapshot). The rig
    /// loads from
    /// real files because reload rejects engines without a config
    /// path.
    #[tokio::test]
    async fn theme_reload_confirms() {
        let dir = std::env::temp_dir().join(format!("theme-manager-mcp-files-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir_all(&dir).expect("dir");
        let config_path = dir.join("config.toml");
        let themes_path = dir.join("themes.toml");
        std::fs::write(&config_path, "").expect("config");
        std::fs::write(&themes_path, HALLOWEEN).expect("themes");
        let engine = Engine::load(&config_path, Some(themes_path), Some(dir.join("state.json"))).expect("engine");
        let (runtime, handle) = ThemeManagerRuntime::with_engine(engine);
        let _task = runtime.spawn();
        let mcp = ThemeManagerMcp::new(handle, InterfaceAuth::open(), ThemeResources::default());
        let result = mcp.theme_reload().await.expect("reload");
        let applied: serde_json::Value = serde_json::from_str(&text_of(&result)).expect("applied json");
        assert_eq!(applied["event"]["kind"], "config_reloaded");
        assert!(applied["snapshot"]["themes"].as_array().expect("themes").len() == 1);
    }

    /// `remote_mutation = "off"` rejects mutating tools while read
    /// tools keep working.
    #[tokio::test]
    async fn policy_off_rejects_mutations() {
        let (task, mut mcp) = running_mcp().await;
        mcp.auth = InterfaceAuth {
            token: None,
            remote_mutation: Some(RemoteMutationPolicy::Off),
            allowed_commands: HashSet::new(),
        };
        assert!(mcp.theme_list().await.is_ok());
        let error = mcp
            .theme_set(Parameters(ThemeNameArgs {
                name: ThemeName::new("Halloween").expect("name"),
            }))
            .await
            .expect_err("rejected");
        assert!(error.message.contains("mutation"));
        drop(task);
    }

    /// The default `ThemeResources` (in-process engine, no files)
    /// lists nothing and rejects every read.
    #[tokio::test]
    async fn resources_default_is_empty() {
        let resources = ThemeResources::default();
        assert!(resources.list().is_empty());
        assert!(resources.read("theme://config").is_err());
    }
}
