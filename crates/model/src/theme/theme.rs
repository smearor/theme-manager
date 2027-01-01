use super::theme_wire::ThemeWire;
use crate::ApplyPlan;
use crate::EffectiveMode;
use crate::FollowConfig;
use crate::ModelError;
use crate::PlannedApply;
use crate::ProviderName;
use crate::ResolvedFragment;
use crate::ThemeFragment;
use crate::ThemeMode;
use crate::ThemeName;
use crate::Validation;
use serde::Deserialize;
use serde::Deserializer;
use serde::Serialize;
use serde::Serializer;
use serde::de::Error as _;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// A complete theme: metadata plus one `ThemeFragment` per provider
/// channel, keyed by `ProviderName` (§4).
///
/// Wire shape: provider keys sit at the theme-table level
/// (`[themes.style.dark]`, `[themes.hyprland.dark]`, ...) next to the
/// metadata fields; unknown keys are rejected.
#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    /// Unique theme name.
    pub name: ThemeName,
    /// Human-readable description for pickers.
    pub description: String,
    /// Preferred scheme resolution (system/dark/light).
    pub mode: ThemeMode,
    /// Icon name for previews (`nf-md-*`).
    pub preview_icon: Option<String>,
    /// Preview image path (`~` normalized at load).
    pub preview_image_path: Option<PathBuf>,
    /// Provider fragments keyed by provider name.
    pub fragments: BTreeMap<ProviderName, ThemeFragment>,
    /// Follow-mode opt-in for wallpaper hints.
    pub follow: FollowConfig,
}

impl Theme {
    /// The providers this theme has fragments for, in plan order.
    pub fn providers(&self) -> Vec<ProviderName> {
        self.fragments.keys().cloned().collect()
    }

    /// Builds the deterministic rollout plan: one step per provider
    /// fragment, in provider-name order (`BTreeMap` iteration), with
    /// dark/light already resolved - providers receive exactly what
    /// to push and never see mode logic (§8.1).
    pub fn plan(&self, effective_mode: EffectiveMode) -> ApplyPlan {
        let steps = self
            .fragments
            .iter()
            .map(|(provider, fragment)| {
                let payload = match fragment {
                    ThemeFragment::Style(fragment) => ResolvedFragment::Style(fragment.for_mode(effective_mode).clone()),
                    ThemeFragment::Hyprland(fragment) => ResolvedFragment::Hyprland(fragment.for_mode(effective_mode).clone()),
                    ThemeFragment::Wallpaper(fragment) => ResolvedFragment::Wallpaper(fragment.clone()),
                    ThemeFragment::Portal(fragment) => ResolvedFragment::Portal(fragment.clone()),
                };
                PlannedApply {
                    provider: provider.clone(),
                    payload,
                }
            })
            .collect();
        ApplyPlan {
            theme: self.name.clone(),
            effective_mode,
            steps,
        }
    }
}

/// The per-theme invariants (§17.1.3): a non-empty `fragments` map
/// plus every fragment valid in its own shape. The theme names
/// itself in error messages, so the context is `()`.
impl Validation for Theme {
    type Context = ();

    fn validate(&self, _context: &()) -> Result<(), ModelError> {
        if self.fragments.is_empty() {
            return Err(ModelError::EmptyThemeFragments { theme: self.name.clone() });
        }
        let owner = format!("theme '{}'", self.name);
        for fragment in self.fragments.values() {
            fragment.validate(&owner)?;
        }
        Ok(())
    }
}

impl<'de> Deserialize<'de> for Theme {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Theme::try_from(ThemeWire::deserialize(deserializer)?).map_err(D::Error::custom)
    }
}

impl Serialize for Theme {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        ThemeWire::from(self.clone()).serialize(serializer)
    }
}

#[cfg(test)]
mod tests {
    use super::Theme;
    use crate::ThemeFragment;

    const HALLOWEEN: &str = r##"
name = "Halloween"
description = "Spooky Halloween theme"
mode = "dark"
preview_icon = "nf-md-ghost"

[style.dark]
named_colors = { accent_color = "#ff6b00", window_bg_color = "#1a0f00" }
palette = { color_1 = "#ff6b00ff" }

[hyprland.dark]
keywords = { "general:col.active_border" = "rgba(ff6b00ee)" }

[wallpaper]
scene = "Halloween"

[follow]
enabled = true
"##;

    #[test]
    fn parses_a_full_theme() {
        let theme: Theme = toml::from_str(HALLOWEEN).expect("theme parses");
        assert_eq!(theme.name.as_str(), "Halloween");
        assert_eq!(theme.providers().len(), 3);
        assert!(theme.follow.enabled);
        assert!(matches!(theme.fragments.values().next(), Some(ThemeFragment::Hyprland(_))));
    }

    #[test]
    fn rejects_unknown_provider_keys() {
        let bad = HALLOWEEN.to_string() + "\n[qt]\nkeywords = {}\n";
        assert!(toml::from_str::<Theme>(&bad).is_err());
    }

    #[test]
    fn theme_round_trips() {
        let theme: Theme = toml::from_str(HALLOWEEN).expect("parse");
        let serialized = toml::to_string(&theme).expect("serialize");
        let reparsed: Theme = toml::from_str(&serialized).expect("reparse");
        assert_eq!(theme, reparsed);
    }
}
