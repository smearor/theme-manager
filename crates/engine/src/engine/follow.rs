use crate::engine::derivation::Derivation;
use smearor_theme_model::ColorScheme;
use theme_manager_model::DomainEvent;
use theme_manager_model::PaletteHint;
use theme_manager_model::WallpaperId;

/// The follow pipeline's runtime state: the global kill-switch, the
/// portal-fed system scheme and the derivation dedupe marker.
pub(crate) struct Follow {
    /// `config.follow_enabled` / `SetFollowEnabled` - gates all
    /// follow derivations.
    pub(crate) enabled: bool,
    /// The last known system scheme (`PortalSource` feeds it;
    /// `ColorScheme::Default` = no preference until then) - the input
    /// to `ThemeMode::resolve`.
    pub(crate) system_scheme: ColorScheme,
    /// The last derivation, for dedupe (same item + colors does not
    /// re-emit).
    last_derivation: Option<Derivation>,
}

impl Follow {
    /// A pipeline state seeded from the config kill-switch.
    pub(crate) fn new(enabled: bool) -> Self {
        Self {
            enabled,
            system_scheme: ColorScheme::default(),
            last_derivation: None,
        }
    }

    /// `WallpaperChanged` - the Phase-1-simulatable follow path:
    /// global switch + the current theme's opt-in + hint presence
    /// gate a `FollowDerived` event carrying the derived named
    /// colors. `hyprland` hint keywords are provider-side (Phase 6
    /// `DerivedPlan`).
    pub(crate) fn derive(&mut self, item: &WallpaperId, hint: Option<&PaletteHint>, theme_opted_in: bool) -> Vec<DomainEvent> {
        let Some(hint) = hint.filter(|_| self.enabled && theme_opted_in) else {
            return Vec::new();
        };
        let colors = hint.named_colors.clone();
        if self.last_derivation.as_ref().is_some_and(|last| last.is_repeat_of(item, &colors)) {
            return Vec::new();
        }
        self.last_derivation = Some(Derivation::new(item.clone(), colors.clone()));
        vec![DomainEvent::FollowDerived {
            wallpaper: item.clone(),
            colors,
        }]
    }
}
