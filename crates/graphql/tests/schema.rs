//! In-process schema tests against a real `ThemeManagerRuntime`
//! (§3.7): query projections, `setTheme` → `Applied` with event +
//! snapshot flip, `previewTheme` without mutation, `themeEvents`
//! filter, `stateChanged`'s seed item and the error `extensions.code`s.

use futures_util::FutureExt;
use futures_util::StreamExt;
use smearor_commons_daemon::InterfaceAuth;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use theme_manager_engine::ConfigFile;
use theme_manager_engine::Engine;
use theme_manager_engine::ThemeRegistry;
use theme_manager_engine::ThemesFile;
use theme_manager_graphql::ThemeManagerSchema;
use theme_manager_graphql::build_schema;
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

fn engine() -> Engine {
    let registry = ThemeRegistry::new(toml::from_str::<ThemesFile>(HALLOWEEN).expect("themes parse").themes).expect("valid themes");
    let config = ConfigFile::default().into_config(None).expect("valid config");
    let state_path = std::env::temp_dir().join(format!("theme-manager-graphql-test-{}-{}.json", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    Engine::new(config, registry, None, state_path)
}

static NEXT: AtomicU64 = AtomicU64::new(0);

/// A running runtime plus its schema, `InterfaceAuth::open()`.
fn running() -> (JoinHandle<()>, ThemeManagerHandle, ThemeManagerSchema) {
    let (runtime, handle) = ThemeManagerRuntime::with_engine(engine());
    let task = runtime.spawn();
    let schema = build_schema(handle.clone(), InterfaceAuth::open());
    (task, handle, schema)
}

/// The `themes`/`current` query projections on a fresh registry.
#[tokio::test]
async fn query_projections() {
    let (_task, _handle, schema) = running();
    let response = schema.execute("{ themes { name mode } current { name } }").await;
    assert!(response.errors.is_empty(), "{:?}", response.errors);
    let data = response.data.into_json().expect("data json");
    assert_eq!(data["themes"][0]["name"], "Halloween");
    assert_eq!(data["themes"][0]["mode"], "DARK");
    assert!(data["current"].is_null());
}

/// `setTheme` resolves on `ThemeApplied` and flips the snapshot.
#[tokio::test]
async fn set_theme_applies_and_flips() {
    let (_task, _handle, schema) = running();
    let response = schema
        .execute(r#"mutation { setTheme(name: "Halloween") { event { kind theme } snapshot { currentTheme } } }"#)
        .await;
    assert!(response.errors.is_empty(), "{:?}", response.errors);
    let applied = response.data.into_json().expect("data json")["setTheme"].clone();
    assert_eq!(applied["event"]["kind"], "THEME_APPLIED");
    assert_eq!(applied["event"]["theme"], "Halloween");
    assert_eq!(applied["snapshot"]["currentTheme"], "Halloween");
    // The query projection sees the settled selection.
    let response = schema.execute("{ current { name } }").await;
    assert_eq!(response.data.into_json().expect("data")["current"]["name"], "Halloween");
}

/// `previewTheme` returns the `ApplyPlan` without touching state.
#[tokio::test]
async fn preview_theme_does_not_apply() {
    let (_task, _handle, schema) = running();
    let response = schema
        .execute(r#"mutation { previewTheme(name: "Halloween") { theme effectiveMode steps { provider } } }"#)
        .await;
    assert!(response.errors.is_empty(), "{:?}", response.errors);
    let plan = response.data.into_json().expect("data json")["previewTheme"].clone();
    assert_eq!(plan["theme"], "Halloween");
    assert_eq!(plan["steps"].as_array().expect("steps").len(), 1);
    let response = schema.execute("{ current { name } }").await;
    assert!(response.data.into_json().expect("data")["current"].is_null());
}

/// An unknown theme surfaces `BAD_USER_INPUT` in `extensions.code`.
#[tokio::test]
async fn unknown_theme_is_bad_user_input() {
    let (_task, _handle, schema) = running();
    let response = schema.execute(r#"mutation { setTheme(name: "Nope") { snapshot { currentTheme } } }"#).await;
    let error = &response.errors[0];
    let code = error
        .extensions
        .as_ref()
        .and_then(|extensions| extensions.get("code"))
        .map(|code| serde_json::to_value(code).expect("code json"))
        .expect("code");
    assert_eq!(code, "BAD_USER_INPUT");
}

/// `themeEvents(kinds)` narrows the stream; the seed event after
/// `setTheme` with a `THEME_CHANGED` filter is the selection flip.
#[tokio::test]
async fn theme_events_filter_narrows() {
    let (_task, handle, schema) = running();
    let mut events = schema.execute_stream("subscription { themeEvents(kinds: [THEME_CHANGED]) { kind theme } }");
    // The subscription's broadcast receiver registers on the first
    // poll - drive it before applying, else the event races ahead.
    let _ = events.next().now_or_never();
    let name = theme_manager_model::ThemeName::new("Halloween").expect("name");
    handle.apply_theme(name).await.expect("applied");
    let item = events.next().await.expect("stream item");
    assert!(item.errors.is_empty(), "{:?}", item.errors);
    let event = item.data.into_json().expect("data")["themeEvents"].clone();
    assert_eq!(event["kind"], "THEME_CHANGED");
    assert_eq!(event["theme"], "Halloween");
}

/// `stateChanged` yields the current snapshot first.
#[tokio::test]
async fn state_changed_seeds_current_snapshot() {
    let (_task, _handle, schema) = running();
    let mut states = schema.execute_stream("subscription { stateChanged { currentTheme effectiveMode } }");
    let item = states.next().await.expect("stream item");
    let snapshot = item.data.into_json().expect("data")["stateChanged"].clone();
    assert!(snapshot["currentTheme"].is_null());
    assert_eq!(snapshot["effectiveMode"], "DARK");
}
