use super::Engine;
use crate::EngineError;
use crate::Load;
use crate::config::Config;
use crate::registry::ThemeRegistry;
use std::time::Instant;
use theme_manager_model::ApplyReport;
use theme_manager_model::DomainEvent;
use theme_manager_model::PaletteHint;
use theme_manager_model::ProviderReport;
use theme_manager_model::ProviderStatus;
use theme_manager_model::ThemeCommand;
use theme_manager_model::ThemeName;
use theme_manager_model::WallpaperId;
use tracing::debug;

/// The command interface: `apply` is the single mutation point -
/// commands go in, `DomainEvent`s come out, a rejected command
/// yields `EngineError` and emits nothing.
impl Engine {
    /// Applies a command; returns the emitted events in order.
    ///
    /// Rejected commands (`EngineError`) mutate nothing and emit
    /// nothing.
    pub fn apply(&mut self, command: &ThemeCommand, now: Instant) -> Result<Vec<DomainEvent>, EngineError> {
        debug!(?command, "apply");
        match command {
            ThemeCommand::ApplyTheme { name } => self.cmd_apply_theme(name, now),
            ThemeCommand::PreviewTheme { name } => self.cmd_preview_theme(name),
            ThemeCommand::SetTargetMode { target, mode } => Ok(vec![self.targets.set_mode(target, *mode)]),
            ThemeCommand::SetFollowEnabled { enabled } => {
                self.follow.enabled = *enabled;
                Ok(vec![DomainEvent::FollowToggled { enabled: *enabled }])
            }
            ThemeCommand::Reload => self.cmd_reload(),
            ThemeCommand::ClearTargetOverrides { target } => {
                self.targets.clear_overrides(target)?;
                Ok(Vec::new())
            }
            ThemeCommand::WallpaperChanged { item, hint } => Ok(self.cmd_wallpaper_changed(item, hint.as_ref())),
            ThemeCommand::PortalColorSchemeChanged { scheme } => {
                self.follow.system_scheme = *scheme;
                Ok(Vec::new())
            }
            ThemeCommand::TargetStyleObserved { label, property } => Ok(vec![self.targets.observe_style(label, property)]),
        }
    }

    /// `ApplyTheme` - resolve the mode, build the plan, mark the
    /// theme current and report per provider step. Provider
    /// execution lands in Phase 2; until then every step reports
    /// `ProviderStatus::Unavailable` (graceful degradation from
    /// day 1, §17.1.3).
    fn cmd_apply_theme(&mut self, name: &ThemeName, now: Instant) -> Result<Vec<DomainEvent>, EngineError> {
        let plan = self.plan(name)?;
        let report = ApplyReport {
            theme: name.clone(),
            reports: plan
                .steps
                .iter()
                .map(|step| ProviderReport {
                    provider: step.provider,
                    status: ProviderStatus::Unavailable,
                    detail: "no provider registered (providers land in phase 2)".to_string(),
                })
                .collect(),
            applied_at: now,
        };
        self.persisted.current_theme = Some(name.clone());
        self.rollout.record(plan.effective_mode, report.clone());
        self.remember(name);
        self.persist_state();
        let mut events = Vec::with_capacity(plan.steps.len() + 2);
        events.push(DomainEvent::ThemeChanged { theme: name.clone() });
        events.extend(plan.steps.iter().map(|step| DomainEvent::ProviderUnavailable { provider: step.provider }));
        events.push(DomainEvent::ThemeApplied { theme: name.clone(), report });
        Ok(events)
    }

    /// `PreviewTheme` - the plan without any state change.
    fn cmd_preview_theme(&mut self, name: &ThemeName) -> Result<Vec<DomainEvent>, EngineError> {
        let plan = self.plan(name)?;
        Ok(vec![DomainEvent::ThemePreviewed { theme: name.clone(), plan }])
    }

    /// `Reload` - re-reads both TOML files from their stored paths.
    /// Validation failure keeps the old state and reports the error.
    fn cmd_reload(&mut self) -> Result<Vec<DomainEvent>, EngineError> {
        let config_path = self.sources.config_path.clone().ok_or(EngineError::NoConfigPath)?;
        let config = Config::load(&config_path)?;
        let themes_path = config.resolved_themes_path(self.sources.themes_override.as_deref(), &config_path);
        let registry = ThemeRegistry::load(&themes_path)?;
        config.validate_default_theme(&registry)?;
        self.sources.config_path = config.source_path;
        self.sources.themes_path = Some(themes_path);
        self.default_theme = config.default_theme;
        self.follow.enabled = config.follow_enabled;
        self.targets.replace_configured(config.targets);
        self.registry = registry;
        Ok(vec![DomainEvent::ConfigReloaded])
    }

    /// `WallpaperChanged` - the theme's own `follow` opt-in needs
    /// registry + current theme, so the engine resolves it and hands
    /// the pipeline a plain bool.
    fn cmd_wallpaper_changed(&mut self, item: &WallpaperId, hint: Option<&PaletteHint>) -> Vec<DomainEvent> {
        let theme_opted_in = self
            .persisted
            .current_theme
            .as_ref()
            .and_then(|name| self.registry.get(name))
            .is_some_and(|theme| theme.follow.enabled);
        self.follow.derive(item, hint, theme_opted_in)
    }

    /// Records the applied theme for every `remember`/`follow`
    /// target (remember = follow ⊃ remember, §6).
    fn remember(&mut self, theme: &ThemeName) {
        for label in self.targets.remembering_labels() {
            self.persisted.remembered.insert(label, theme.clone());
        }
    }

    /// Writes `state.json` - soft-fail, never breaks an apply.
    fn persist_state(&self) {
        self.persisted.save(&self.sources.state_path);
    }
}
