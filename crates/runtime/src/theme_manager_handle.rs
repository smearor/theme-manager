use crate::Confirmed;
use crate::DispatchError;
use crate::ThemeManagerEnvelope;
use smearor_commons_daemon::CommandEnvelope;
use smearor_commons_daemon::RuntimeHandle;
use theme_manager_model::DomainEvent;
use theme_manager_model::ThemeCommand;
use theme_manager_model::ThemeName;
use theme_manager_model::ThemeSnapshot;
use tokio::sync::broadcast;
use tokio::sync::mpsc::error::SendError;
use tokio::sync::mpsc::error::TrySendError;
use tokio::sync::watch;

/// Cloneable consumer-side handle for the interface crates (Phase 3:
/// GraphQL, D-Bus, MCP) and tests.
///
/// A wrapper around the shared
/// [`RuntimeHandle<DomainEvent, ThemeSnapshot, ThemeManagerEnvelope>`]:
/// command sending, event subscription, snapshot access and
/// confirmed-dispatch semantics delegate to it.
#[derive(Clone)]
pub struct ThemeManagerHandle {
    /// The shared handle trio: events, snapshot and the envelope
    /// command channel.
    inner: RuntimeHandle<DomainEvent, ThemeSnapshot, ThemeManagerEnvelope>,
}

impl ThemeManagerHandle {
    /// Creates the consumer-side channel ends - called by
    /// [`crate::ThemeManagerRuntime::with_engine`], which pairs the
    /// halves.
    pub(super) fn new(inner: RuntimeHandle<DomainEvent, ThemeSnapshot, ThemeManagerEnvelope>) -> Self {
        Self { inner }
    }

    /// Subscribes to the domain event stream.
    ///
    /// Each call returns an independent receiver; lagging receivers
    /// drop the oldest events.
    pub fn subscribe(&self) -> broadcast::Receiver<DomainEvent> {
        self.inner.subscribe()
    }

    /// The latest published snapshot.
    pub fn snapshot(&self) -> ThemeSnapshot {
        self.inner.snapshot()
    }

    /// Watches the snapshot for change notifications.
    pub fn watch_snapshot(&self) -> watch::Receiver<ThemeSnapshot> {
        self.inner.watch_snapshot()
    }

    /// Sends a command to the engine task (async).
    ///
    /// Fire-and-forget: the acknowledgement is dropped. The error
    /// carries the rejected command back, boxed to keep `Result`
    /// small.
    pub async fn send_command(&self, command: ThemeCommand) -> Result<(), Box<SendError<ThemeCommand>>> {
        let (envelope, _ack) = CommandEnvelope::new(command);
        self.inner.send_command(envelope).await.map_err(|error| Box::new(SendError(error.0.command)))
    }

    /// Non-blocking variant of [`Self::send_command`].
    pub fn try_send_command(&self, command: ThemeCommand) -> Result<(), Box<TrySendError<ThemeCommand>>> {
        let (envelope, _ack) = CommandEnvelope::new(command);
        self.inner.try_send_command(envelope).map_err(|error| {
            Box::new(match *error {
                TrySendError::Full(envelope) => TrySendError::Full(envelope.command),
                TrySendError::Closed(envelope) => TrySendError::Closed(envelope.command),
            })
        })
    }

    /// Sends `command` and waits for the runtime's acknowledgement:
    /// the command was applied (or rejected), its events broadcast
    /// and its snapshot published - honest confirmation semantics for
    /// interface mutations instead of fire-and-forget.
    ///
    /// Delegates to [`RuntimeHandle::send_acked`]: the ack is the
    /// confirmation - correlated to *this* command - and the first
    /// [`DomainEvent`] accepted by `matches` on the way to the ack
    /// rides along. Commands that apply without emitting (a
    /// `PortalColorSchemeChanged`, a `ClearTargetOverrides`) still
    /// ack and return `event: None`. A rejected command surfaces as
    /// [`DispatchError::Rejected`].
    pub async fn send_confirmed(&self, command: ThemeCommand, matches: impl Fn(&DomainEvent) -> bool) -> Result<Confirmed, DispatchError> {
        self.inner.send_acked(command, matches).await
    }

    /// `ApplyTheme` confirmed on its `ThemeApplied` event - the
    /// interface mutation's common case.
    pub async fn apply_theme(&self, name: ThemeName) -> Result<Confirmed, DispatchError> {
        let matches = {
            let name = name.clone();
            move |event: &DomainEvent| matches!(event, DomainEvent::ThemeApplied { theme, .. } if theme == &name)
        };
        self.send_confirmed(ThemeCommand::ApplyTheme { name }, matches).await
    }

    /// `Reload` confirmed on `ConfigReloaded`.
    pub async fn reload(&self) -> Result<Confirmed, DispatchError> {
        self.send_confirmed(ThemeCommand::Reload, |event| matches!(event, DomainEvent::ConfigReloaded))
            .await
    }
}
