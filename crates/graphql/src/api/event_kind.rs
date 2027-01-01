use theme_manager_model::DomainEvent;

/// The subscription-filter vocabulary: one variant per
/// [`DomainEvent`] kind plus `LAGGED`, the synthetic notification a
/// broadcast lag produces (see [`ThemeEvent::lagged`](super::ThemeEvent::lagged)).
#[derive(async_graphql::Enum, Debug, Clone, Copy, PartialEq, Eq, Hash)]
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
    /// and this notification; `skipped` carries the count.
    Lagged,
}

impl From<&DomainEvent> for EventKind {
    fn from(event: &DomainEvent) -> Self {
        match event {
            DomainEvent::ThemeChanged { .. } => Self::ThemeChanged,
            DomainEvent::ThemeApplied { .. } => Self::ThemeApplied,
            DomainEvent::ThemePreviewed { .. } => Self::ThemePreviewed,
            DomainEvent::TargetModeChanged { .. } => Self::TargetModeChanged,
            DomainEvent::FollowDerived { .. } => Self::FollowDerived,
            DomainEvent::FollowToggled { .. } => Self::FollowToggled,
            DomainEvent::ConfigReloaded => Self::ConfigReloaded,
            DomainEvent::ProviderUnavailable { .. } => Self::ProviderUnavailable,
            DomainEvent::StyleOverrideObserved { .. } => Self::StyleOverrideObserved,
        }
    }
}
