//! `ThemeEvent` - the public item type of the `themeEvents`
//! subscription stream - and `EventKind`, its filter vocabulary.

use serde::Deserialize;
use serde::Serialize;
use theme_manager_model::DomainEvent;
use theme_manager_model::schema;

/// One item of the `themeEvents` stream.
///
/// [`ThemeEvent::Domain`] wraps the engine's domain event; the
/// synthetic [`ThemeEvent::Lagged`] is emitted by the server when
/// the broadcast channel dropped events faster than the subscriber
/// consumed them - subscribers should re-read
/// [`crate::ThemeManagerClient::snapshot`] to resynchronize.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum ThemeEvent {
    /// A domain event of the theme manager.
    Domain(DomainEvent),
    /// `skipped` events were dropped between engine and subscriber.
    Lagged {
        /// Number of dropped events.
        skipped: u64,
    },
}

/// The `themeEvents` filter vocabulary - one variant per
/// [`DomainEvent`] kind plus `LAGGED`, the synthetic lag
/// notification (always passes the filter). Mirrors the schema's
/// `EventKind` enum; the wire names are `SCREAMING_SNAKE_CASE`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EventKind {
    /// The active theme changed (before provider execution).
    ThemeChanged,
    /// A theme rollout completed - carries the provider reports.
    ThemeApplied,
    /// A preview plan was computed without applying it.
    ThemePreviewed,
    /// A target's `StyleMode` changed.
    TargetModeChanged,
    /// A wallpaper hint was derived into named colors and pushed.
    FollowDerived,
    /// The global follow switch changed.
    FollowToggled,
    /// Config and themes were reloaded.
    ConfigReloaded,
    /// A provider reported itself unreachable during an apply.
    ProviderUnavailable,
    /// A manual `Style1` write on a managed target was observed.
    StyleOverrideObserved,
    /// Synthetic: events were dropped between the last delivered one
    /// and this notification.
    Lagged,
}

impl cynic::Enum for EventKind {
    type SchemaType = schema::EventKind;
}

impl schema::variable::Variable for EventKind {
    const TYPE: cynic::variables::VariableType = cynic::variables::VariableType::Named("EventKind");
}

cynic::impl_coercions!(EventKind, schema::EventKind);
