//! Golden-output tests per subcommand (§3.7) against a real
//! `theme-manager-graphql` testserver, plus endpoint/token error
//! paths. The binary address comes from `CARGO_BIN_EXE_theme-ctl`.

use smearor_commons_daemon::InterfaceAuth;
use std::process::Command;
use std::process::Output;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use theme_manager_engine::Engine;
use theme_manager_runtime::ThemeManagerHandle;
use theme_manager_runtime::ThemeManagerRuntime;
use tokio::task::JoinHandle;

const HALLOWEEN: &str = r##"
[[themes]]
name = "Halloween"
mode = "dark"
description = "Spooky season"

[themes.style.dark]
named_colors = { accent_color = "#ff6b00" }
"##;

static NEXT: AtomicU64 = AtomicU64::new(0);

/// Runtime + GraphQL server on an ephemeral port; the engine loads
/// from real files so `reload` works.
async fn spawn_server(auth: InterfaceAuth) -> (JoinHandle<()>, JoinHandle<std::io::Result<()>>, ThemeManagerHandle, String) {
    let dir = std::env::temp_dir().join(format!("theme-manager-cli-test-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    std::fs::create_dir_all(&dir).expect("dir");
    let config_path = dir.join("config.toml");
    std::fs::write(&config_path, "").expect("config");
    std::fs::write(dir.join("themes.toml"), HALLOWEEN).expect("themes");
    let engine = Engine::load(&config_path, Some(dir.join("themes.toml")), Some(dir.join("state.json"))).expect("engine");
    let (runtime, handle) = ThemeManagerRuntime::with_engine(engine);
    let runtime_task = runtime.spawn();
    let addr = {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        listener.local_addr().expect("addr")
    };
    let serve_task = tokio::spawn(theme_manager_graphql::serve(handle.clone(), addr, auth));
    for _ in 0..100 {
        if tokio::net::TcpStream::connect(addr).await.is_ok() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    (runtime_task, serve_task, handle, format!("http://{addr}/graphql"))
}

/// Runs `theme-ctl --endpoint <url> <args>` and returns its output.
fn run(url: &str, args: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_theme-ctl"));
    command.args(["--endpoint", url]).args(args);
    command.output().expect("spawn theme-ctl")
}

/// Asserts a successful run and returns stdout.
fn ok_stdout(url: &str, args: &[&str]) -> String {
    let output = run(url, args);
    assert!(output.status.success(), "{args:?} failed: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).expect("utf8")
}

/// `list` prints the table; `-v` the detail blocks; `--json` a
/// parseable document.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn list_variants() {
    let (_rt, _srv, _handle, url) = spawn_server(InterfaceAuth::open()).await;
    let table = ok_stdout(&url, &["list"]);
    assert!(table.contains("NAME"), "{table}");
    assert!(table.contains("Halloween"), "{table}");
    let verbose = ok_stdout(&url, &["list", "-v"]);
    assert!(verbose.contains("description: Spooky season"), "{verbose}");
    let json: serde_json::Value = serde_json::from_str(&ok_stdout(&url, &["--json", "list"])).expect("json");
    assert_eq!(json[0]["name"], "Halloween");
}

/// `set` prints the rollout; `current`/`snapshot`/`preview` their
/// projections.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn set_current_snapshot_preview() {
    let (_rt, _srv, _handle, url) = spawn_server(InterfaceAuth::open()).await;
    assert!(ok_stdout(&url, &["current"]).contains("no theme applied"));
    let set = ok_stdout(&url, &["set", "Halloween"]);
    assert!(set.contains("set: Halloween applied"), "{set}");
    assert!(set.contains("style:"), "{set}");
    assert!(ok_stdout(&url, &["current"]).contains("Halloween (dark, effective: dark)"));
    let snapshot = ok_stdout(&url, &["snapshot"]);
    assert!(snapshot.contains("current:   Halloween"), "{snapshot}");
    let verbose = ok_stdout(&url, &["current", "-v"]);
    assert!(verbose.contains("current:   Halloween"), "{verbose}");
    let preview = ok_stdout(&url, &["preview", "Halloween"]);
    assert!(preview.contains("Halloween (effective: dark)"), "{preview}");
}

/// `mode`/`follow`/`clear`/`reload` print their confirmations.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn mutation_confirmations() {
    let (_rt, _srv, _handle, url) = spawn_server(InterfaceAuth::open()).await;
    assert!(ok_stdout(&url, &["mode", "bogus", "follow"]).contains("mode:"));
    assert!(ok_stdout(&url, &["follow", "off"]).contains("follow:"));
    assert!(ok_stdout(&url, &["reload"]).contains("reload:"));
    assert!(!ok_stdout(&url, &["mode", "bogus", "follow"]).is_empty());
    // `clear` on the target `mode` just created confirms.
    assert!(ok_stdout(&url, &["clear", "bogus"]).contains("clear:"));
}

/// `--json` switches mutation output to the `Applied` document.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn json_mutation_output() {
    let (_rt, _srv, _handle, url) = spawn_server(InterfaceAuth::open()).await;
    let applied: serde_json::Value = serde_json::from_str(&ok_stdout(&url, &["--json", "set", "Halloween"])).expect("json");
    assert_eq!(applied["event"]["Domain"]["theme"], "Halloween");
    assert_eq!(applied["snapshot"]["current_theme"], "Halloween");
}

/// An unreachable endpoint fails with a nonzero exit.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unreachable_endpoint_errors() {
    let output = run("http://127.0.0.1:1/graphql", &["list"]);
    assert!(!output.status.success());
    assert!(!String::from_utf8_lossy(&output.stderr).is_empty());
}

/// A bearer-guarded server rejects missing and accepts the issued
/// `--token`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn token_flag() {
    let token = smearor_commons_daemon::AuthToken::generate().expect("token");
    let (_rt, _srv, _handle, url) = spawn_server(InterfaceAuth::bearer(token.clone())).await;
    // No resolvable token on this host → the call must fail.
    let denied = run(&url, &["list"]);
    assert!(!denied.status.success());
    let mut command = Command::new(env!("CARGO_BIN_EXE_theme-ctl"));
    let output = command.args(["--endpoint", &url, "--token", token.as_str(), "list"]).output().expect("spawn");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}

/// `shell-completions print` works without a daemon.
#[test]
fn shell_completions_print() {
    let output = Command::new(env!("CARGO_BIN_EXE_theme-ctl"))
        .args(["shell-completions", "print", "bash"])
        .output()
        .expect("spawn");
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("theme-ctl"));
}
