use std::io;
use std::net::SocketAddr;

use async_graphql::Data;
use async_graphql::http::ALL_WEBSOCKET_PROTOCOLS;
use async_graphql::http::GraphiQLSource;
use async_graphql_axum::GraphQL;
use async_graphql_axum::GraphQLProtocol;
use async_graphql_axum::GraphQLWebSocket;
use axum::Router;
use axum::extract::Request;
use axum::extract::State;
use axum::extract::ws::WebSocketUpgrade;
use axum::http::StatusCode;
use axum::http::header::AUTHORIZATION;
use axum::middleware;
use axum::middleware::Next;
use axum::response::Html;
use axum::response::IntoResponse;
use axum::response::Response;
use axum::routing::get;
use axum::routing::post_service;
use theme_manager_runtime::ThemeManagerHandle;
use tokio::net::TcpListener;
use tracing::info;

use super::GraphqlError;
use super::InterfaceAuth;
use super::MutationRoot;
use super::QueryRoot;
use super::SubscriptionRoot;
use super::ThemeManagerSchema;

/// Builds the schema with the runtime handle and the interface auth in
/// its data.
pub fn build_schema(handle: ThemeManagerHandle, auth: InterfaceAuth) -> ThemeManagerSchema {
    ThemeManagerSchema::build(QueryRoot, MutationRoot, SubscriptionRoot)
        .data(handle)
        .data(auth)
        .finish()
}

/// Serves the GraphQL endpoint bound to `addr`.
///
/// Routes: `GET /` serves GraphiQL, `POST /graphql` executes queries and
/// mutations behind the Bearer-token check, `GET /graphql` upgrades to
/// `graphql-transport-ws` for subscriptions whose `connection_init`
/// payload must carry `authToken`.
pub async fn serve(handle: ThemeManagerHandle, addr: SocketAddr, auth: InterfaceAuth) -> io::Result<()> {
    let schema = build_schema(handle, auth.clone());
    let app = Router::new()
        .route("/", get(graphiql))
        .route(
            "/graphql",
            post_service(GraphQL::new(schema.clone())).route_layer(middleware::from_fn_with_state(auth.clone(), bearer_auth)),
        )
        .route("/graphql", get(graphql_ws).with_state((schema, auth)));
    let listener = TcpListener::bind(addr).await?;
    info!(%addr, "GraphQL endpoint listening");
    axum::serve(listener, app).await
}

/// Enforces `Authorization: Bearer <token>` on the HTTP route; skipped
/// when auth is disabled (`InterfaceAuth::token == None`).
async fn bearer_auth(State(auth): State<InterfaceAuth>, request: Request, next: Next) -> Result<Response, StatusCode> {
    if auth.accepts_bearer(request.headers().get(AUTHORIZATION).and_then(|value| value.to_str().ok())) {
        Ok(next.run(request).await)
    } else {
        Err(StatusCode::UNAUTHORIZED)
    }
}

/// Upgrades to `graphql-transport-ws`; authentication happens in the
/// protocol's `connection_init` message because WebSocket upgrade headers
/// cannot be set by every client.
async fn graphql_ws(ws: WebSocketUpgrade, protocol: GraphQLProtocol, State((schema, auth)): State<(ThemeManagerSchema, InterfaceAuth)>) -> impl IntoResponse {
    ws.protocols(ALL_WEBSOCKET_PROTOCOLS).on_upgrade(move |stream| {
        GraphQLWebSocket::new(stream, schema, protocol)
            .on_connection_init(move |payload| {
                let auth = auth.clone();
                async move {
                    if auth.accepts_token(payload.get("authToken").and_then(|value| value.as_str())) {
                        Ok(Data::default())
                    } else {
                        Err(GraphqlError::Unauthorized.into_error())
                    }
                }
            })
            .serve()
    })
}

/// GraphiQL IDE for manual queries during development.
async fn graphiql() -> impl IntoResponse {
    Html(GraphiQLSource::build().endpoint("/graphql").subscription_endpoint("/graphql").finish())
}

#[cfg(test)]
mod tests {
    use super::*;
    use smearor_commons_daemon::AuthToken;
    use std::process;
    use std::sync::atomic::AtomicU64;
    use std::sync::atomic::Ordering;
    use std::time::Duration;
    use theme_manager_engine::ConfigFile;
    use theme_manager_engine::Engine;
    use theme_manager_engine::ThemeRegistry;
    use theme_manager_engine::ThemesFile;
    use theme_manager_runtime::ThemeManagerRuntime;
    use tokio_stream::StreamExt;

    /// One theme so `theme`/`setTheme`/`previewTheme` have a target.
    const HALLOWEEN: &str = r##"
[[themes]]
name = "Halloween"
mode = "dark"

[themes.style.dark]
named_colors = { accent_color = "#ff6b00" }
"##;

    static NEXT: AtomicU64 = AtomicU64::new(0);

    /// Auth with no token - exercises the schema without the
    /// credential layer.
    fn open_auth() -> InterfaceAuth {
        InterfaceAuth::open()
    }

    /// A runtime/handle pair on a scratch state file - the spawned
    /// task answers confirmed dispatches until the handles drop.
    fn runtime() -> (tokio::task::JoinHandle<()>, ThemeManagerHandle) {
        let registry = ThemeRegistry::new(toml::from_str::<ThemesFile>(HALLOWEEN).expect("themes parse").themes).expect("valid themes");
        let config = ConfigFile::default().into_config(None).expect("valid config");
        let state_path = std::env::temp_dir().join(format!("theme-manager-graphql-test-{}-{}.json", process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        let (runtime, handle) = ThemeManagerRuntime::with_engine(Engine::new(config, registry, None, state_path));
        (runtime.spawn(), handle)
    }

    #[test]
    fn schema_sdl_matches_checked_in_document() {
        let schema = ThemeManagerSchema::build(QueryRoot, MutationRoot, SubscriptionRoot).finish();
        assert_eq!(schema.sdl().trim_end(), include_str!("../schema.graphql").trim_end());
    }

    #[tokio::test]
    async fn snapshot_query_reads_the_snapshot() {
        let (_task, handle) = runtime();
        let schema = build_schema(handle, open_auth());
        let result = schema
            .execute("{ snapshot { effectiveMode followEnabled currentTheme themes { name } } }")
            .await;
        assert!(result.errors.is_empty(), "errors: {:?}", result.errors);
        let data = result.data.into_json().expect("data as json");
        assert_eq!(data["snapshot"]["themes"].as_array().map(Vec::len), Some(1));
    }

    #[tokio::test]
    async fn theme_query_finds_by_name() {
        let (_task, handle) = runtime();
        let schema = build_schema(handle, open_auth());
        let result = schema
            .execute(r#"{ theme(name: "Halloween") { name mode } missing: theme(name: "missing") { name } }"#)
            .await;
        assert!(result.errors.is_empty(), "errors: {:?}", result.errors);
        let data = result.data.into_json().expect("data as json");
        assert_eq!(data["theme"]["name"].as_str(), Some("Halloween"));
        assert!(data["missing"].is_null());
    }

    #[tokio::test]
    async fn set_theme_resolves_on_theme_applied() {
        let (_task, handle) = runtime();
        let schema = build_schema(handle, open_auth());
        let result = tokio::time::timeout(
            Duration::from_secs(10),
            schema.execute(r#"mutation { setTheme(name: "Halloween") { event { kind } snapshot { currentTheme } } }"#),
        )
        .await
        .expect("mutation within timeout");
        assert!(result.errors.is_empty(), "errors: {:?}", result.errors);
        let data = result.data.into_json().expect("data as json");
        assert_eq!(data["setTheme"]["event"]["kind"].as_str(), Some("THEME_APPLIED"));
        assert_eq!(data["setTheme"]["snapshot"]["currentTheme"].as_str(), Some("Halloween"));
    }

    #[tokio::test]
    async fn preview_theme_returns_the_plan_without_applying() {
        let (_task, handle) = runtime();
        let schema = build_schema(handle, open_auth());
        let result = schema
            .execute(r#"mutation { previewTheme(name: "Halloween") { theme steps { provider payload } } }"#)
            .await;
        assert!(result.errors.is_empty(), "errors: {:?}", result.errors);
        let data = result.data.into_json().expect("data as json");
        assert_eq!(data["previewTheme"]["theme"].as_str(), Some("Halloween"));
        assert!(data["previewTheme"]["steps"].as_array().is_some_and(|steps| !steps.is_empty()), "steps: {data}");
    }

    #[tokio::test]
    async fn theme_events_rejects_an_empty_kinds_filter() {
        let (_task, handle) = runtime();
        let schema = build_schema(handle, open_auth());
        let mut stream = schema.execute_stream("subscription { themeEvents(kinds: []) { kind } }");
        let response = tokio::time::timeout(Duration::from_secs(2), stream.next())
            .await
            .expect("response within timeout")
            .expect("a response item");
        assert!(response.errors.iter().any(|error| error.message.contains("kinds")), "errors: {:?}", response.errors);
    }

    #[tokio::test]
    async fn theme_events_delivers_matching_kinds() {
        let (_task, handle) = runtime();
        let schema = build_schema(handle.clone(), open_auth());
        let mut stream = schema.execute_stream("subscription { themeEvents(kinds: [THEME_APPLIED]) { kind theme } }");
        // `execute_stream` is lazy: the resolver - and with it the
        // broadcast receiver - only registers on the first poll, so the
        // apply must not run before it.
        let next = tokio::spawn(async move { stream.next().await });
        tokio::time::sleep(Duration::from_millis(50)).await;
        handle.apply_theme("Halloween".parse().expect("theme name")).await.expect("apply");
        let response = tokio::time::timeout(Duration::from_secs(5), next)
            .await
            .expect("event within timeout")
            .expect("next task")
            .expect("a response item");
        assert!(response.errors.is_empty(), "errors: {:?}", response.errors);
        let data = response.data.into_json().expect("data as json");
        assert_eq!(data["themeEvents"]["kind"].as_str(), Some("THEME_APPLIED"));
    }

    #[test]
    fn bearer_and_token_checks() {
        use axum::http::HeaderValue;
        let token = AuthToken::generate().expect("token");
        let auth = InterfaceAuth::bearer(token.clone());
        assert!(!auth.accepts_bearer(None));
        let mut headers = axum::http::HeaderMap::new();
        headers.insert(AUTHORIZATION, HeaderValue::from_str(&format!("Bearer {}", token.as_str())).expect("header"));
        assert!(auth.accepts_bearer(headers.get(AUTHORIZATION).and_then(|value| value.to_str().ok())));
        assert!(!auth.accepts_token(None));
        assert!(!auth.accepts_token(Some("wrong")));
        assert!(auth.accepts_token(Some(token.as_str())));
        // Open auth accepts anything.
        assert!(open_auth().accepts_bearer(None));
        assert!(open_auth().accepts_token(None));
    }
}
