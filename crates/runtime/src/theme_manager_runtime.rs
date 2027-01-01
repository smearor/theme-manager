use crate::ThemeManagerEnvelope;
use crate::ThemeManagerHandle;
use smearor_commons_daemon::RuntimeHub;
use smearor_commons_daemon::sd_notify;
use theme_manager_engine::Engine;
use theme_manager_engine::EngineError;
use theme_manager_model::DomainEvent;
use theme_manager_model::ThemeCommand;
use theme_manager_model::ThemeName;
use theme_manager_model::ThemeSnapshot;
use theme_manager_providers::ProviderRegistry;
use tokio::time::Instant;
use tracing::warn;

/// Daemon-side runtime: owns the [`Engine`], applies commands and
/// publishes events/snapshots through the shared
/// [`RuntimeHub`]/[`RuntimeHandle`](smearor_commons_daemon::RuntimeHandle)
/// trio.
///
/// Created once per daemon; the cloneable [`ThemeManagerHandle`] is
/// handed to the interface servers (Phase 3: GraphQL, D-Bus, MCP).
/// `run`/`spawn` consume the runtime into the engine task.
///
/// The loop is purely event-driven - the `wallpaperd` pattern without
/// a ticker arm: `ThemeCommand`s are the only input; the
/// follow-debounce timer lands in Phase 6 as a `sleep_until` select
/// arm.
pub struct ThemeManagerRuntime {
    /// The authoritative headless state machine.
    engine: Engine,
    /// The provider dispatch table - `ApplyTheme`'s async execution
    /// half (§2.3).
    providers: ProviderRegistry,
    /// The engine-side half of the hub channels - events, snapshots
    /// and the command queue.
    hub: RuntimeHub<DomainEvent, ThemeSnapshot, ThemeManagerEnvelope>,
}

impl ThemeManagerRuntime {
    /// Creates the runtime/handle pair for `engine`; the initial
    /// [`Engine::snapshot`] seeds the watch channel. `ApplyTheme`
    /// runs against an empty registry (every step `Unavailable`).
    pub fn with_engine(engine: Engine) -> (Self, ThemeManagerHandle) {
        Self::with_providers(engine, ProviderRegistry::new())
    }

    /// The runtime/handle pair with a real provider table - the
    /// daemon's construction (§2.3 orchestration).
    pub fn with_providers(engine: Engine, providers: ProviderRegistry) -> (Self, ThemeManagerHandle) {
        let (hub, handle) = RuntimeHub::new(engine.snapshot());
        (Self { engine, providers, hub }, ThemeManagerHandle::new(handle))
    }

    /// Runs the engine task until the command channel closes (all
    /// handles dropped).
    ///
    /// The [`sd_notify::Watchdog`] arm feeds `WATCHDOG=1` when systemd
    /// configured `WatchdogSec`; disarmed it pends forever and costs
    /// nothing.
    pub async fn run(mut self) {
        let mut watchdog = sd_notify::Watchdog::new();
        loop {
            tokio::select! {
                envelope = self.hub.commands.recv() => {
                    match envelope {
                        Some(envelope) => {
                            let now = Instant::now().into_std();
                            let ack = self.dispatch(envelope.command, now).await;
                            // The ack resolves after publish, so a
                            // `send_confirmed` sees the events and the
                            // snapshot of its own application.
                            let _ = envelope.ack.send(ack);
                        }
                        None => break,
                    }
                }
                _ = watchdog.feed_when_due() => {}
            }
        }
    }

    /// Spawns [`Self::run`] on the current tokio runtime - the
    /// daemon's engine task.
    pub fn spawn(self) -> tokio::task::JoinHandle<()> {
        tokio::spawn(self.run())
    }

    /// One command: `ApplyTheme` takes the two-stage provider path
    /// (§2.3), every other command is the engine's single-stage
    /// `apply`.
    async fn dispatch(&mut self, command: ThemeCommand, now: std::time::Instant) -> Result<(), EngineError> {
        if let ThemeCommand::ApplyTheme { name } = command {
            return self.apply_theme(name, now).await;
        }
        match self.engine.apply(&command, now) {
            Ok(events) => {
                self.publish(events);
                Ok(())
            }
            Err(error) => {
                warn!(%error, "theme command rejected");
                Err(error)
            }
        }
    }

    /// `ApplyTheme`'s two-stage path (§2.3): `begin_apply` resolves
    /// the mode, marks the theme current and emits `ThemeChanged`;
    /// the provider registry executes the plan asynchronously;
    /// `record_report` persists and emits `ThemeApplied`. The ack
    /// resolves after `ThemeApplied` - a `send_confirmed` caller
    /// sees every provider report.
    async fn apply_theme(&mut self, name: ThemeName, now: std::time::Instant) -> Result<(), EngineError> {
        let pending = match self.engine.begin_apply(&name) {
            Ok(pending) => pending,
            Err(error) => {
                warn!(%error, "theme command rejected");
                return Err(error);
            }
        };
        self.publish(vec![pending.event]);
        let context = self.engine.apply_context(&pending.plan);
        let report = self.providers.apply_all(&pending.plan, &context).await;
        let events = self.engine.record_report(&pending.plan, report, now);
        self.publish(events);
        Ok(())
    }

    /// Publishes the events of one application plus the resulting
    /// snapshot; empty event lists still refresh the snapshot (some
    /// commands mutate without emitting, e.g.
    /// `PortalColorSchemeChanged`).
    fn publish(&self, events: Vec<DomainEvent>) {
        for event in events {
            self.hub.publish_event(event);
        }
        self.hub.publish_snapshot(self.engine.snapshot());
    }
}

#[cfg(test)]
mod tests {
    use super::ThemeManagerRuntime;
    use crate::DispatchError;
    use std::sync::atomic::AtomicU64;
    use std::sync::atomic::Ordering;
    use theme_manager_engine::ConfigFile;
    use theme_manager_engine::Engine;
    use theme_manager_engine::EngineError;
    use theme_manager_engine::ThemeRegistry;
    use theme_manager_engine::ThemesFile;
    use theme_manager_model::DomainEvent;
    use theme_manager_model::ThemeCommand;
    use theme_manager_model::ThemeName;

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
        let state_path = std::env::temp_dir().join(format!("theme-manager-runtime-test-{}-{}.json", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        Engine::new(config, registry, None, state_path)
    }

    static NEXT: AtomicU64 = AtomicU64::new(0);

    /// Command over the handle -> event broadcast + snapshot flip
    /// (the Phase-1.6 runtime test). Without registered providers
    /// every step reports `Unavailable`.
    #[tokio::test]
    async fn apply_theme_confirms_event_and_flips_snapshot() {
        let (runtime, handle) = ThemeManagerRuntime::with_engine(engine());
        let task = runtime.spawn();
        let name = ThemeName::new("Halloween").expect("name");
        let confirmed = handle
            .send_confirmed(
                ThemeCommand::ApplyTheme { name: name.clone() },
                |event| matches!(event, DomainEvent::ThemeApplied { theme, .. } if theme == &name),
            )
            .await
            .expect("confirmed");
        assert!(matches!(confirmed.event, Some(DomainEvent::ThemeApplied { .. })));
        assert_eq!(confirmed.snapshot.current_theme.map(|theme| theme.as_str().to_string()), Some("Halloween".to_string()));
        drop(handle);
        task.await.expect("runtime task");
    }

    /// The Phase-2.3 orchestration: a registered provider receives
    /// its `PlannedApply` step and its report lands in `ThemeApplied`.
    struct RecordingProvider {
        /// The steps the provider was asked to apply.
        received: std::sync::Arc<std::sync::Mutex<Vec<theme_manager_model::PlannedApply>>>,
    }

    impl theme_manager_model::ThemeProvider for RecordingProvider {
        fn name(&self) -> theme_manager_model::ProviderName {
            theme_manager_model::ProviderName::Style
        }

        fn available<'a>(&'a self) -> std::pin::Pin<Box<dyn std::future::Future<Output = bool> + Send + 'a>> {
            Box::pin(async { true })
        }

        fn apply<'a>(
            &'a self,
            step: &'a theme_manager_model::PlannedApply,
            _context: &'a theme_manager_model::ApplyContext,
        ) -> std::pin::Pin<Box<dyn std::future::Future<Output = theme_manager_model::ProviderReport> + Send + 'a>> {
            Box::pin(async move {
                self.received.lock().expect("received").push(step.clone());
                theme_manager_model::ProviderReport {
                    provider: step.provider,
                    status: theme_manager_model::ProviderStatus::Applied,
                    detail: "recorded".to_string(),
                }
            })
        }
    }

    #[tokio::test]
    async fn registered_provider_receives_the_step_and_reports() {
        let received = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let mut providers = theme_manager_providers::ProviderRegistry::new();
        providers.register(RecordingProvider { received: received.clone() });
        let (runtime, handle) = ThemeManagerRuntime::with_providers(engine(), providers);
        let task = runtime.spawn();
        let name = ThemeName::new("Halloween").expect("name");
        let confirmed = handle.apply_theme(name.clone()).await.expect("confirmed");
        match confirmed.event {
            Some(DomainEvent::ThemeApplied { report, .. }) => {
                assert!(matches!(
                    report.reports.as_slice(),
                    [theme_manager_model::ProviderReport {
                        status: theme_manager_model::ProviderStatus::Applied,
                        ..
                    }]
                ));
            }
            other => panic!("expected ThemeApplied, got {other:?}"),
        }
        assert_eq!(received.lock().expect("received").len(), 1);
        drop(handle);
        task.await.expect("runtime task");
    }

    /// An engine rejection surfaces as `DispatchError::Rejected`.
    #[tokio::test]
    async fn rejected_command_surfaces_engine_error() {
        let (runtime, handle) = ThemeManagerRuntime::with_engine(engine());
        let task = runtime.spawn();
        let result = handle
            .send_confirmed(
                ThemeCommand::ApplyTheme {
                    name: ThemeName::new("Nope").expect("name"),
                },
                |_| true,
            )
            .await;
        assert!(matches!(result, Err(DispatchError::Rejected(EngineError::UnknownTheme { .. }))));
        drop(handle);
        task.await.expect("runtime task");
    }

    /// A command that mutates without emitting (`SetFollowEnabled`'s
    /// sibling `PortalColorSchemeChanged` is fully silent) resolves
    /// the ack with `event: None`.
    #[tokio::test]
    async fn silent_command_acks_without_event() {
        let (runtime, handle) = ThemeManagerRuntime::with_engine(engine());
        let task = runtime.spawn();
        let confirmed = handle
            .send_confirmed(
                ThemeCommand::PortalColorSchemeChanged {
                    scheme: theme_manager_model::ColorScheme::PreferDark,
                },
                |_| true,
            )
            .await
            .expect("acked");
        assert!(confirmed.event.is_none());
        drop(handle);
        task.await.expect("runtime task");
    }

    /// Dropping every handle closes the command channel and ends the
    /// runtime task.
    #[tokio::test]
    async fn run_ends_when_handles_drop() {
        let (runtime, handle) = ThemeManagerRuntime::with_engine(engine());
        let task = runtime.spawn();
        drop(handle);
        task.await.expect("runtime task");
    }
}
