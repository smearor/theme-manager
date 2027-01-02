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
        for property in changed_properties(previous, next) {
            let _ = match property {
                Property::CurrentTheme => self.current_theme_changed(emitter).await,
                Property::AvailableThemes => self.available_themes_changed(emitter).await,
                Property::EffectiveMode => self.effective_mode_changed(emitter).await,
                Property::FollowEnabled => self.follow_enabled_changed(emitter).await,
                Property::Targets => self.targets_changed(emitter).await,
            };
        }
    }
}

/// A `io.smearor.ThemeManager1` property as diffed by
/// [`changed_properties`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Property {
    /// `CurrentTheme` moved.
    CurrentTheme,
    /// `AvailableThemes` moved.
    AvailableThemes,
    /// `EffectiveMode` moved.
    EffectiveMode,
    /// `FollowEnabled` moved.
    FollowEnabled,
    /// `Targets` moved.
    Targets,
}

/// The properties that moved between `previous` and `next`, in
/// declaration order - the pure core of `emit_properties_changed`,
/// testable without a `SignalEmitter`.
pub(crate) fn changed_properties(previous: &ThemeSnapshot, next: &ThemeSnapshot) -> Vec<Property> {
    let mut changed = Vec::with_capacity(5);
    if previous.current_theme != next.current_theme {
        changed.push(Property::CurrentTheme);
    }
    if previous.theme_names() != next.theme_names() {
        changed.push(Property::AvailableThemes);
    }
    if previous.effective_mode != next.effective_mode {
        changed.push(Property::EffectiveMode);
    }
    if previous.follow_enabled != next.follow_enabled {
        changed.push(Property::FollowEnabled);
    }
    if targets_map(&previous.targets) != targets_map(&next.targets) {
        changed.push(Property::Targets);
    }
    changed
}
