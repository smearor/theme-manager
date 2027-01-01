//! `serve` - runs the D-Bus service on the session bus and forwards
//! domain events as signals until the engine runtime stops.

use smearor_commons_daemon::SnapshotDiff;
use theme_manager_model::BusName;
use theme_manager_runtime::ThemeManagerHandle;
use tracing::info;
use zbus::Connection;
use zbus::connection;
use zbus::object_server::SignalEmitter;

use crate::service::ThemeManagerService;

/// Default well-known bus name of the daemon's D-Bus service - a
/// `bus_name` override lets a second daemon instance coexist with the
/// first.
pub const BUS_NAME: &str = "io.smearor.ThemeManager";

/// Object path of the theme manager service.
pub const OBJECT_PATH: &str = "/io/smearor/ThemeManager";

/// Serves `io.smearor.ThemeManager1` on the session bus, forwards
/// [`DomainEvent`](theme_manager_model::DomainEvent)s from the
/// runtime's broadcast channel as D-Bus signals and diffs the
/// snapshot watch into `PropertiesChanged`.
///
/// `bus_name` is the well-known name to request on the session bus
/// ([`BUS_NAME`] by default).
///
/// Returns when the connection builder fails (no session bus, name
/// already owned); an engine shutdown only stops the signal forwarder -
/// methods stay callable while the daemon lives.
pub async fn serve(handle: ThemeManagerHandle, bus_name: &BusName) -> zbus::Result<()> {
    let connection = connection::Builder::session()
        .name(bus_name.as_str())
        .serve_at(OBJECT_PATH, ThemeManagerService::new(handle.clone()))
        .build()
        .await?;
    info!(bus = %bus_name, path = OBJECT_PATH, "D-Bus service listening");
    run_on(connection, handle).await
}

/// The forwarding half of [`serve`] on an already-built connection -
/// the test seam that lets tests run the full interface against a
/// private `dbus-daemon` instead of the session bus.
///
/// Emits the event signals and `PropertiesChanged` until the event
/// broadcast closes; then pends forever so methods stay callable
/// while the connection lives.
pub(crate) async fn run_on(connection: Connection, handle: ThemeManagerHandle) -> zbus::Result<()> {
    let emitter = SignalEmitter::new(&connection, OBJECT_PATH)?;
    // A second service instance for the generated `<property>_changed`
    // emitters - they resolve through `&self`.
    let service = ThemeManagerService::new(handle.clone());
    service.run_with_snapshots(handle.subscribe(), handle.watch_snapshot(), emitter).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::io::BufRead;
    use std::io::BufReader;
    use std::process::Child;
    use std::process::Command;
    use std::process::Stdio;
    use std::sync::atomic::AtomicU64;
    use std::sync::atomic::Ordering;
    use std::time::Duration;
    use theme_manager_engine::ConfigFile;
    use theme_manager_engine::Engine;
    use theme_manager_engine::ThemeRegistry;
    use theme_manager_engine::ThemesFile;
    use theme_manager_runtime::ThemeManagerRuntime;
    use tokio_stream::StreamExt;

    use zbus::OwnedVariant;

    /// The client-side dict shape - `OwnedVariant` so replies
    /// deserialize without a body borrow.
    type OwnedSvDict = HashMap<String, OwnedVariant>;

    /// One theme so `ListThemes`/`SetTheme`/`PreviewTheme` have a
    /// target.
    const HALLOWEEN: &str = r##"
[[themes]]
name = "Halloween"
mode = "dark"

[themes.style.dark]
named_colors = { accent_color = "#ff6b00" }
"##;

    static NEXT: AtomicU64 = AtomicU64::new(0);

    /// A private `dbus-daemon --session` for the test - the service
    /// and the client connect to its printed address, so the tests
    /// never touch the user's session bus.
    struct PrivateBus {
        /// The daemon process - killed on drop.
        child: Child,
        /// Its `--print-address` output, e.g. `unix:path=/tmp/dbus-…`.
        address: String,
    }

    impl PrivateBus {
        /// Spawns the private bus; `None` when `dbus-daemon` is
        /// missing (the tests degrade to skips).
        fn spawn() -> Option<Self> {
            let mut child = Command::new("dbus-daemon")
                .args(["--session", "--print-address", "--nofork"])
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .ok()?;
            let mut line = String::new();
            let mut reader = BufReader::new(child.stdout.take()?);
            reader.read_line(&mut line).ok()?;
            let address = line.trim().to_string();
            (!address.is_empty()).then(|| Self { child, address })
        }
    }

    impl Drop for PrivateBus {
        fn drop(&mut self) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }

    /// A runtime/handle pair on a scratch state file - the spawned
    /// task answers confirmed dispatches until the handles drop.
    fn runtime() -> (tokio::task::JoinHandle<()>, ThemeManagerHandle) {
        let registry = ThemeRegistry::new(toml::from_str::<ThemesFile>(HALLOWEEN).expect("themes parse").themes).expect("valid themes");
        let config = ConfigFile::default().into_config(None).expect("valid config");
        let state_path = std::env::temp_dir().join(format!("theme-manager-dbus-test-{}-{}.json", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        let (runtime, handle) = ThemeManagerRuntime::with_engine(Engine::new(config, registry, None, state_path));
        (runtime.spawn(), handle)
    }

    /// The private bus + service connection + forwarder + client
    /// proxy in one fixture; `None` without `dbus-daemon`.
    async fn fixture() -> Option<(PrivateBus, ThemeManagerHandle, zbus::Proxy<'static>)> {
        let bus = PrivateBus::spawn()?;
        let (_task, handle) = runtime();
        let bus_name = format!("io.smearor.ThemeManager.Test{}", std::process::id());
        let service = connection::Builder::address(bus.address.as_str())
            .name(bus_name.as_str())
            .serve_at(OBJECT_PATH, ThemeManagerService::new(handle.clone()))
            .build()
            .await
            .expect("service connection");
        tokio::spawn(run_on(service, handle.clone()));
        let client = connection::Builder::address(bus.address.as_str()).build().await.expect("client connection");
        let proxy = zbus::Proxy::new(&client, bus_name.clone(), OBJECT_PATH, "io.smearor.ThemeManager1")
            .await
            .expect("proxy");
        Some((bus, handle, proxy))
    }

    #[tokio::test]
    async fn list_describe_and_get_theme() {
        let Some((_bus, _handle, proxy)) = fixture().await else {
            return;
        };
        let themes: Vec<OwnedSvDict> = proxy.call("ListThemes", &()).await.expect("ListThemes");
        assert_eq!(themes.len(), 1);
        let name: String = String::try_from(themes[0]["name"].clone()).expect("name is a string");
        assert_eq!(name, "Halloween");
        let providers: Vec<String> = Vec::<String>::try_from(themes[0]["providers"].clone()).expect("providers is as");
        assert_eq!(providers, vec!["style".to_string()]);

        let dict: OwnedSvDict = proxy.call("DescribeTheme", &("Halloween",)).await.expect("DescribeTheme");
        let mode: String = String::try_from(dict["mode"].clone()).expect("mode is a string");
        assert_eq!(mode, "dark");
        // An unknown name is an InvalidArgs reply, not a panic.
        assert!(proxy.call::<_, _, OwnedSvDict>("DescribeTheme", &("missing",)).await.is_err());

        // GetTheme before any apply: '' per §9.
        let current: String = proxy.call("GetTheme", &()).await.expect("GetTheme");
        assert_eq!(current, "");
        let property: String = proxy.get_property("CurrentTheme").await.expect("CurrentTheme");
        assert_eq!(property, "");
        // `Targets` is `a{ss}` - empty before any target is seen.
        let targets: HashMap<String, String> = proxy.get_property("Targets").await.expect("Targets");
        assert!(targets.is_empty());
        let names: Vec<String> = proxy.get_property("AvailableThemes").await.expect("AvailableThemes");
        assert_eq!(names, vec!["Halloween".to_string()]);
    }

    #[tokio::test]
    async fn set_theme_confirms_and_signals() {
        let Some((_bus, _handle, proxy)) = fixture().await else {
            return;
        };
        let mut applied = proxy.receive_signal("ThemeApplied").await.expect("signal stream");
        let mut changed = proxy.receive_signal("ThemeChanged").await.expect("signal stream");
        proxy.call::<_, _, ()>("SetTheme", &("Halloween",)).await.expect("SetTheme");
        // SetTheme returned only after ThemeApplied - the snapshot
        // flipped already.
        let current: String = proxy.call("GetTheme", &()).await.expect("GetTheme");
        assert_eq!(current, "Halloween");

        // Both signals fire in order; ThemeApplied carries the
        // `a{sv}` report dict.
        let signal = tokio::time::timeout(Duration::from_secs(5), changed.next())
            .await
            .expect("ThemeChanged within timeout")
            .expect("signal item");
        let (theme,): (String,) = signal.body().deserialize().expect("ThemeChanged body");
        assert_eq!(theme, "Halloween");

        let signal = tokio::time::timeout(Duration::from_secs(5), applied.next())
            .await
            .expect("ThemeApplied within timeout")
            .expect("signal item");
        let body = signal.body().deserialize::<(String, OwnedSvDict)>().expect("ThemeApplied body");
        let (theme, report) = body;
        assert_eq!(theme, "Halloween");
        let reports = Vec::<OwnedSvDict>::try_from(report["reports"].clone()).expect("reports is aa{sv}");
        assert!(!reports.is_empty());
    }

    #[tokio::test]
    async fn preview_returns_the_plan_dict() {
        let Some((_bus, _handle, proxy)) = fixture().await else {
            return;
        };
        let dict: OwnedSvDict = proxy.call("PreviewTheme", &("Halloween",)).await.expect("PreviewTheme");
        let theme: String = String::try_from(dict["theme"].clone()).expect("theme is a string");
        assert_eq!(theme, "Halloween");
        let mode: String = String::try_from(dict["effective_mode"].clone()).expect("mode is a string");
        assert_eq!(mode, "dark");
        let steps = Vec::<OwnedSvDict>::try_from(dict["steps"].clone()).expect("steps is aa{sv}");
        let provider: String = String::try_from(steps[0]["provider"].clone()).expect("provider is a string");
        assert_eq!(provider, "style");
        // Preview leaves the state untouched.
        let current: String = proxy.call("GetTheme", &()).await.expect("GetTheme");
        assert_eq!(current, "");
    }

    #[tokio::test]
    async fn follow_enabled_property_write_flips_and_notifies() {
        let Some((_bus, handle, proxy)) = fixture().await else {
            return;
        };
        assert!(handle.snapshot().follow_enabled);
        let properties = zbus::fdo::PropertiesProxy::builder(proxy.connection())
            .destination(proxy.destination())
            .path(OBJECT_PATH)
            .build()
            .await
            .expect("properties proxy");
        let mut changes = properties.receive_properties_changed().await.expect("signal stream");
        proxy.call::<_, _, ()>("SetFollowEnabled", &(false,)).await.expect("SetFollowEnabled");
        assert!(!handle.snapshot().follow_enabled);
        // PropertiesChanged on `FollowEnabled` (and no missing
        // property read).
        let signal = tokio::time::timeout(Duration::from_secs(5), changes.next())
            .await
            .expect("PropertiesChanged within timeout")
            .expect("signal item");
        let args = signal.args().expect("args");
        let interface = args.interface_name.to_string();
        let changed = args.changed_properties;
        assert_eq!(interface, "io.smearor.ThemeManager1");
        assert!(changed.contains_key("FollowEnabled"), "changed keys: {:?}", changed.keys().collect::<Vec<_>>());
        let property: bool = proxy.get_property("FollowEnabled").await.expect("FollowEnabled");
        assert!(!property);
    }
}
