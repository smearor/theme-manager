//! Round-trip tests against a real `theme-manager-graphql`
//! testserver (§3.7): query/mutation over cynic, subscription
//! reception and the token error paths.

use futures_util::StreamExt;
use smearor_commons_daemon::AuthToken;
use smearor_commons_daemon::InterfaceAuth;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use theme_manager_client::Endpoint;
use theme_manager_client::ThemeEvent;
use theme_manager_client::ThemeEventsFilter;
use theme_manager_client::ThemeManagerClient;
use theme_manager_engine::ConfigFile;
use theme_manager_engine::Engine;
use theme_manager_engine::ThemeRegistry;
use theme_manager_engine::ThemesFile;
use theme_manager_model::DomainEvent;
use theme_manager_model::ThemeName;
use theme_manager_runtime::ThemeManagerHandle;
use theme_manager_runtime::ThemeManagerRuntime;
use tokio::task::JoinHandle;

const HALLOWEEN: &str = r##"
[[themes]]
name = "Halloween"
mode = "dark"

[themes.style.dark]
named_colors = { accent_color = "#ff6b00" }
"##;

static NEXT: AtomicU64 = AtomicU64::new(0);

fn engine() -> Engine {
    let registry = ThemeRegistry::new(toml::from_str::<ThemesFile>(HALLOWEEN).expect("themes parse").themes).expect("valid themes");
    let config = ConfigFile::default().into_config(None).expect("valid config");
    let state_path = std::env::temp_dir().join(format!("theme-manager-client-test-{}-{}.json", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    Engine::new(config, registry, None, state_path)
}

/// Runtime + GraphQL server on an ephemeral port under `auth` -
/// returns the endpoint URL clients connect to.
async fn spawn_server(auth: InterfaceAuth) -> (JoinHandle<()>, JoinHandle<std::io::Result<()>>, ThemeManagerHandle, String) {
    let (runtime, handle) = ThemeManagerRuntime::with_engine(engine());
    let runtime_task = runtime.spawn();
    // Bind-and-drop to claim a free port; `serve` rebinds it.
    let addr = {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        listener.local_addr().expect("addr")
    };
    let serve_task = tokio::spawn(theme_manager_graphql::serve(handle.clone(), addr, auth));
    // Wait until the listener accepted a connection before handing
    // out the URL - `serve` binds asynchronously inside its task.
    for _ in 0..100 {
        if tokio::net::TcpStream::connect(addr).await.is_ok() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    (runtime_task, serve_task, handle, format!("http://{addr}/graphql"))
}

/// Queries and mutations decode into model types over the wire.
#[tokio::test]
async fn query_mutation_roundtrip() {
    let (_rt, _srv, _handle, url) = spawn_server(InterfaceAuth::open()).await;
    let client = ThemeManagerClient::unauthenticated(Endpoint::new(url)).expect("client");
    let themes = client.list_themes().await.expect("themes");
    assert_eq!(themes.len(), 1);
    assert_eq!(themes[0].name.as_str(), "Halloween");
    assert!(client.current_theme().await.expect("current").is_none());
    let applied = client.set_theme(ThemeName::new("Halloween").expect("name")).await.expect("set");
    assert!(matches!(applied.event, Some(ThemeEvent::Domain(DomainEvent::ThemeApplied { .. }))));
    assert_eq!(applied.snapshot.current_theme.as_ref().map(|name| name.as_str()), Some("Halloween"));
    let current = client.current_theme().await.expect("current").expect("theme");
    assert_eq!(current.name.as_str(), "Halloween");
}

/// `preview_theme` returns the `ApplyPlan` without applying.
#[tokio::test]
async fn preview_returns_plan() {
    let (_rt, _srv, _handle, url) = spawn_server(InterfaceAuth::open()).await;
    let client = ThemeManagerClient::unauthenticated(Endpoint::new(url)).expect("client");
    let plan = client.preview_theme(ThemeName::new("Halloween").expect("name")).await.expect("preview");
    assert_eq!(plan.steps.len(), 1);
    assert!(client.current_theme().await.expect("current").is_none());
}

/// The events subscription receives the apply's domain events.
#[tokio::test]
async fn subscription_receives_events() {
    let (_rt, _srv, _handle, url) = spawn_server(InterfaceAuth::open()).await;
    let client = ThemeManagerClient::unauthenticated(Endpoint::new(url)).expect("client");
    let events = client.subscribe_events(&ThemeEventsFilter::all()).await.expect("subscribe");
    futures_util::pin_mut!(events);
    client.set_theme(ThemeName::new("Halloween").expect("name")).await.expect("set");
    // Provider-less rig: `ProviderUnavailable` notices ride between
    // `ThemeChanged` and `ThemeApplied` - collect until the apply
    // confirmation closes the sequence.
    let mut kinds = Vec::new();
    loop {
        let event = tokio::time::timeout(std::time::Duration::from_secs(10), events.next())
            .await
            .expect("event within 10s")
            .expect("stream item")
            .expect("event ok");
        if let ThemeEvent::Domain(domain) = event {
            let done = matches!(domain, DomainEvent::ThemeApplied { .. });
            kinds.push(domain);
            if done {
                break;
            }
        }
    }
    assert!(matches!(kinds[0], DomainEvent::ThemeChanged { .. }), "{kinds:?}");
    assert!(matches!(kinds.last(), Some(DomainEvent::ThemeApplied { .. })), "{kinds:?}");
}

/// `state_changes` seeds the current snapshot.
#[tokio::test]
async fn state_changes_seeds_snapshot() {
    let (_rt, _srv, _handle, url) = spawn_server(InterfaceAuth::open()).await;
    let client = ThemeManagerClient::unauthenticated(Endpoint::new(url)).expect("client");
    let states = client.state_changes().await.expect("subscribe");
    futures_util::pin_mut!(states);
    let snapshot = tokio::time::timeout(std::time::Duration::from_secs(10), states.next())
        .await
        .expect("snapshot within 10s")
        .expect("stream item")
        .expect("snapshot ok");
    assert!(snapshot.current_theme.is_none());
    assert_eq!(snapshot.themes.len(), 1);
}

/// A bearer-guarded server rejects unauthenticated and wrong-token
/// clients and accepts the issued token.
#[tokio::test]
async fn token_paths() {
    let token = AuthToken::generate().expect("token");
    let (_rt, _srv, _handle, url) = spawn_server(InterfaceAuth::bearer(token.clone())).await;
    let endpoint = Endpoint::new(url);

    let anonymous = ThemeManagerClient::unauthenticated(endpoint.clone()).expect("client");
    assert!(anonymous.list_themes().await.is_err(), "unauthenticated must fail");

    let wrong = ThemeManagerClient::with_token(endpoint.clone(), "deadbeef".repeat(8)).expect("client");
    assert!(wrong.list_themes().await.is_err(), "wrong token must fail");

    let client = ThemeManagerClient::with_token(endpoint, token.as_str()).expect("client");
    assert_eq!(client.list_themes().await.expect("themes").len(), 1);
}
