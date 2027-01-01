//! Domain-event to D-Bus signal mapping plus the snapshot-diff
//! `PropertiesChanged` emission - the [`EventSink`] impl dispatches
//! one [`DomainEvent`] onto the matching `ThemeManagerService`
//! signal, [`SnapshotDiff`] diffs two snapshots against the
//! property set.

use smearor_commons_daemon::EventSink;
use smearor_commons_daemon::SnapshotDiff;
use theme_manager_model::DomainEvent;
use theme_manager_model::SvDict;
use theme_manager_model::ThemeSnapshot;
use zbus::object_server::SignalEmitter;

use crate::service::ThemeManagerService;
use crate::wire::named_colors_map;
use crate::wire::targets_map;

impl EventSink for ThemeManagerService {
    type Event = DomainEvent;
    type Error = zbus::Error;

    /// Maps one domain event onto its D-Bus signal. The remaining
    /// event kinds have no dedicated signal - their effect reaches
    /// subscribers through `PropertiesChanged` (`TargetModeChanged`
    /// → `Targets`, `FollowToggled` → `FollowEnabled`,
    /// `ConfigReloaded` → `AvailableThemes`/`CurrentTheme`,
    /// `ThemePreviewed` stays signal-less by design).
    async fn emit(&self, emitter: &SignalEmitter<'_>, event: &DomainEvent) -> zbus::Result<()> {
        match event {
            DomainEvent::ThemeChanged { theme } => Self::theme_changed(emitter, &theme.to_string()).await,
            DomainEvent::ThemeApplied { theme, report } => Self::theme_applied(emitter, &theme.to_string(), SvDict::from(report)).await,
            DomainEvent::FollowDerived { colors, .. } => Self::follow_derived(emitter, named_colors_map(colors)).await,
            _ => Ok(()),
        }
    }

    /// Emits the synthetic `ThemeEventsLagged` signal when the
    /// broadcast channel dropped events faster than the forwarder
    /// consumed them - subscribers should re-read the properties.
    async fn lagged(&self, emitter: &SignalEmitter<'_>, skipped: u64) -> zbus::Result<()> {
        Self::theme_events_lagged(emitter, skipped).await
    }
}

impl SnapshotDiff for ThemeManagerService {
    type Snapshot = ThemeSnapshot;

    /// Diffs two snapshots against the property set and emits
    /// `PropertiesChanged` for every field that moved - the
    /// zbus-generated `<property>_changed` emitters issue the
    /// standard `org.freedesktop.DBus.Properties.PropertiesChanged`
    /// signal.
    async fn emit_properties_changed(&self, emitter: &SignalEmitter<'_>, previous: &ThemeSnapshot, next: &ThemeSnapshot) {
        if previous.current_theme != next.current_theme {
            let _ = self.current_theme_changed(emitter).await;
        }
        if previous.theme_names() != next.theme_names() {
            let _ = self.available_themes_changed(emitter).await;
        }
        if previous.effective_mode != next.effective_mode {
            let _ = self.effective_mode_changed(emitter).await;
        }
        if previous.follow_enabled != next.follow_enabled {
            let _ = self.follow_enabled_changed(emitter).await;
        }
        if targets_map(&previous.targets) != targets_map(&next.targets) {
            let _ = self.targets_changed(emitter).await;
        }
    }
}
