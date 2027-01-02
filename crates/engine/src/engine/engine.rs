use crate::EngineError;
use crate::Load;
use crate::config::Config;
use crate::engine::follow::Follow;
use crate::engine::rollout::Rollout;
use crate::engine::sources::Sources;
use crate::engine::targets::Targets;
use crate::persistence::PersistedState;
use crate::registry::ThemeRegistry;
use std::path::Path;
use std::path::PathBuf;
use theme_manager_model::ApplyPlan;
use theme_manager_model::ThemeInfo;
use theme_manager_model::ThemeName;
use theme_manager_model::ThemeSnapshot;

/// The theme-manager state machine.
///
/// Owns the theme registry, the target table, the last known system
/// color-scheme and the remember-state - each as a named state
/// cluster (`Targets`, `Follow`, `Rollout`, `PersistedState`,
/// `Sources`). See the crate docs for the apply contract.
pub struct Engine {
    /// File locations + overrides - all `Reload` targets.
    pub(super) sources: Sources,
    /// `ThemeName -> Theme` index.
    pub(super) registry: ThemeRegistry,
    /// The theme applied at startup (`default_theme`).
    pub(super) default_theme: Option<ThemeName>,
    /// Configured targets + self-reported modes + manual writes.
    pub(super) targets: Targets,
    /// Follow pipeline state (kill-switch, system scheme, dedupe).
    pub(super) follow: Follow,
    /// The volatile outcome of the last apply.
    pub(super) rollout: Rollout,
    /// The `state.json` mirror (`current_theme` + `remembered`).
    pub(super) persisted: PersistedState,
}

impl Engine {
    /// Builds the engine from validated parts and restores
    /// `state.json` (`current_theme` + remembered themes).
    ///
    /// `themes_override` is the CLI `--themes` flag - it wins over
    /// `config.themes_path` on `Reload` as well.
    pub fn new(config: Config, registry: ThemeRegistry, themes_override: Option<PathBuf>, state_path: PathBuf) -> Self {
        let themes_path = config
            .source_path
            .as_deref()
            .map(|path| config.resolved_themes_path(themes_override.as_deref(), path));
        Self {
            sources: Sources {
                config_path: config.source_path,
                themes_override,
                themes_path,
                state_path: state_path.clone(),
            },
            registry,
            default_theme: config.default_theme,
            targets: Targets::new(config.targets),
            follow: Follow::new(config.follow_enabled),
            rollout: Rollout::default(),
            persisted: PersistedState::load(&state_path),
        }
    }

    /// Loads `config.toml` + `themes.toml` + `state.json` and
    /// validates cross-references (`default_theme` must name a
    /// registered theme).
    ///
    /// `themes_path` overrides `config.themes_path` (the daemon's
    /// `--themes` flag); `state_path` defaults to the XDG state dir.
    pub fn load(config_path: impl AsRef<Path>, themes_path: Option<PathBuf>, state_path: Option<PathBuf>) -> Result<Self, EngineError> {
        let config_path = config_path.as_ref();
        let config = Config::load(config_path)?;
        let resolved_themes_path = config.resolved_themes_path(themes_path.as_deref(), config_path);
        let registry = ThemeRegistry::load(&resolved_themes_path)?;
        config.validate_default_theme(&registry)?;
        Ok(Self::new(config, registry, themes_path, state_path.unwrap_or_else(PersistedState::default_path)))
    }

    /// The deterministic plan for `name` without applying it - the
    /// `PreviewTheme` payload and the Phase-2 split point
    /// (`engine.plan` -> `registry.apply_all` -> `engine.record_report`).
    pub fn plan(&self, name: &ThemeName) -> Result<ApplyPlan, EngineError> {
        let theme = self.registry.get(name).ok_or_else(|| EngineError::UnknownTheme { theme: name.clone() })?;
        Ok(theme.plan(theme.mode.resolve(self.follow.system_scheme)))
    }

    /// The watch-channel projection (§8.7).
    pub fn snapshot(&self) -> ThemeSnapshot {
        ThemeSnapshot {
            themes: self.registry.iter().map(ThemeInfo::from).collect(),
            current_theme: self.persisted.current_theme.clone(),
            effective_mode: self.rollout.effective_mode,
            follow_enabled: self.follow.enabled,
            targets: self.targets.statuses(),
            last_apply: self.rollout.report.clone(),
        }
    }

    /// The resolved `config.toml`/`themes.toml` paths - `None` when
    /// the engine was built in-process (tests). The MCP read-only
    /// resources serve these files.
    pub fn source_paths(&self) -> (Option<&Path>, Option<&Path>) {
        (self.sources.config_path.as_deref(), self.sources.themes_path.as_deref())
    }

    /// `default_theme` from the config - the daemon applies it after
    /// spawn.
    pub fn default_theme(&self) -> Option<&ThemeName> {
        self.default_theme.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::Engine;
    use crate::ConfigFile;
    use crate::EngineError;
    use crate::ThemeRegistry;
    use smearor_theme_model::ColorScheme;
    use std::collections::BTreeMap;
    use std::time::Instant;
    use theme_manager_model::ApplyReport;
    use theme_manager_model::DomainEvent;
    use theme_manager_model::EffectiveMode;
    use theme_manager_model::Label;
    use theme_manager_model::PaletteHint;
    use theme_manager_model::ProviderReport;
    use theme_manager_model::ProviderStatus;
    use theme_manager_model::StyleMode;
    use theme_manager_model::ThemeCommand;
    use theme_manager_model::ThemeName;
    use theme_manager_model::WallpaperId;

    const HALLOWEEN: &str = r##"
[[themes]]
name = "Halloween"
mode = "dark"

[themes.style.dark]
named_colors = { accent_color = "#ff6b00" }

[themes.follow]
enabled = true
"##;

    const SYSTEM_THEME: &str = r##"
[[themes]]
name = "Smearor"
mode = "system"

[themes.style.dark]
named_colors = { window_bg_color = "#101010" }

[themes.style.light]
named_colors = { window_bg_color = "#fafafa" }
"##;

    fn engine(themes: &str) -> Engine {
        let registry = ThemeRegistry::new(toml::from_str::<crate::ThemesFile>(themes).expect("themes parse").themes).expect("valid themes");
        let config = ConfigFile::default().into_config(None).expect("valid config");
        let state_path = std::env::temp_dir().join(format!("theme-manager-engine-test-{}-{}.json", std::process::id(), next_id()));
        Engine::new(config, registry, None, state_path)
    }

    /// Every test gets its own `state.json` - a shared temp path
    /// would leak `current_theme` between tests in the same process.
    fn next_id() -> u64 {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    }

    /// The two-stage path a runtime drives: `begin_apply` →
    /// `record_report`.
    fn apply_theme(engine: &mut Engine, name: &str, reports: Vec<ProviderReport>) {
        let name = ThemeName::new(name).expect("name");
        let pending = engine.begin_apply(&name).expect("begin_apply");
        let report = ApplyReport {
            theme: pending.plan.theme.clone(),
            reports,
            applied_at: Instant::now(),
        };
        engine.record_report(&pending.plan, report, Instant::now());
    }

    #[test]
    fn apply_theme_is_runtime_orchestrated() {
        let mut engine = engine(HALLOWEEN);
        let result = engine.apply(
            &ThemeCommand::ApplyTheme {
                name: ThemeName::new("Halloween").expect("name"),
            },
            Instant::now(),
        );
        assert!(matches!(result, Err(EngineError::ApplyThemeIsOrchestrated)));
        assert!(engine.snapshot().current_theme.is_none());
    }

    #[test]
    fn begin_apply_then_record_report_emits_the_rollout() {
        let mut engine = engine(HALLOWEEN);
        let name = ThemeName::new("Halloween").expect("name");
        let pending = engine.begin_apply(&name).expect("begin_apply");
        assert!(matches!(pending.event, DomainEvent::ThemeChanged { .. }));
        assert_eq!(engine.snapshot().current_theme.map(|name| name.as_str().to_string()), Some("Halloween".to_string()));
        let report = ApplyReport {
            theme: name.clone(),
            reports: pending
                .plan
                .steps
                .iter()
                .map(|step| ProviderReport {
                    provider: step.provider,
                    status: ProviderStatus::Unavailable,
                    detail: "no provider registered".to_string(),
                })
                .collect(),
            applied_at: Instant::now(),
        };
        let events = engine.record_report(&pending.plan, report, Instant::now());
        assert!(events.iter().any(|event| matches!(event, DomainEvent::ProviderUnavailable { .. })));
        assert!(matches!(events.last(), Some(DomainEvent::ThemeApplied { .. })));
        assert!(engine.snapshot().last_apply.is_some());
    }

    #[test]
    fn record_report_emits_unavailable_only_for_skipped_steps() {
        let mut engine = engine(HALLOWEEN);
        let name = ThemeName::new("Halloween").expect("name");
        let pending = engine.begin_apply(&name).expect("begin_apply");
        let report = ApplyReport {
            theme: name,
            reports: pending
                .plan
                .steps
                .iter()
                .map(|step| theme_manager_model::ProviderReport {
                    provider: step.provider,
                    status: ProviderStatus::Applied,
                    detail: "applied".to_string(),
                })
                .collect(),
            applied_at: Instant::now(),
        };
        let events = engine.record_report(&pending.plan, report, Instant::now());
        assert!(matches!(events.as_slice(), [DomainEvent::ThemeApplied { .. }]));
    }

    #[test]
    fn apply_theme_rejects_unknown_themes() {
        let mut engine = engine(HALLOWEEN);
        let result = engine.begin_apply(&ThemeName::new("Nope").expect("name"));
        assert!(matches!(result, Err(EngineError::UnknownTheme { .. })));
        assert!(engine.snapshot().current_theme.is_none());
    }

    #[test]
    fn system_theme_resolves_against_the_portal_scheme() {
        let mut engine = engine(SYSTEM_THEME);
        engine
            .apply(
                &ThemeCommand::PortalColorSchemeChanged {
                    scheme: ColorScheme::PreferLight,
                },
                Instant::now(),
            )
            .expect("scheme");
        let plan = engine.plan(&ThemeName::new("Smearor").expect("name")).expect("plan");
        assert_eq!(plan.effective_mode, EffectiveMode::Light);
    }

    #[test]
    fn follow_requires_switch_opt_in_and_hint() {
        let mut engine = engine(HALLOWEEN);
        let item = WallpaperId::new("clip-1").expect("id");
        let hint = PaletteHint {
            named_colors: theme_manager_model::NamedColors::from(BTreeMap::from([("accent_color".to_string(), "#00a1e4".to_string())])),
            ..Default::default()
        };
        // No theme applied yet -> no opt-in -> no derivation.
        let events = engine
            .apply(
                &ThemeCommand::WallpaperChanged {
                    item: item.clone(),
                    hint: Some(hint.clone()),
                },
                Instant::now(),
            )
            .expect("wallpaper");
        assert!(events.is_empty());
        // Halloween opts in (follow.enabled) but the global switch is
        // on by default -> apply the theme first.
        apply_theme(&mut engine, "Halloween", Vec::new());
        let events = engine
            .apply(
                &ThemeCommand::WallpaperChanged {
                    item: item.clone(),
                    hint: Some(hint.clone()),
                },
                Instant::now(),
            )
            .expect("wallpaper");
        assert!(matches!(events.as_slice(), [DomainEvent::FollowDerived { .. }]));
        // Same item + same colors dedupes.
        let events = engine
            .apply(
                &ThemeCommand::WallpaperChanged {
                    item: item.clone(),
                    hint: Some(hint.clone()),
                },
                Instant::now(),
            )
            .expect("wallpaper");
        assert!(events.is_empty());
        // Hint-less change emits nothing.
        let events = engine
            .apply(&ThemeCommand::WallpaperChanged { item, hint: None }, Instant::now())
            .expect("wallpaper");
        assert!(events.is_empty());
    }

    #[test]
    fn set_target_mode_creates_targets_and_emits() {
        let mut engine = engine(HALLOWEEN);
        let label = Label::new("photo-book").expect("label");
        let events = engine
            .apply(
                &ThemeCommand::SetTargetMode {
                    target: label.clone(),
                    mode: StyleMode::Follow,
                },
                Instant::now(),
            )
            .expect("mode");
        assert!(matches!(events.as_slice(), [DomainEvent::TargetModeChanged { .. }]));
        let status = engine.snapshot().targets.into_iter().find(|target| target.label == label).expect("status");
        assert_eq!(status.effective_mode, StyleMode::Follow);
    }

    #[test]
    fn reload_without_config_path_fails() {
        let mut engine = engine(HALLOWEEN);
        assert!(matches!(engine.apply(&ThemeCommand::Reload, Instant::now()), Err(EngineError::NoConfigPath)));
    }

    #[test]
    fn clear_overrides_rejects_unknown_targets() {
        let mut engine = engine(HALLOWEEN);
        let result = engine.apply(
            &ThemeCommand::ClearTargetOverrides {
                target: Label::new("ghost").expect("label"),
            },
            Instant::now(),
        );
        assert!(matches!(result, Err(EngineError::UnknownTarget { .. })));
    }

    #[test]
    fn preview_does_not_mutate() {
        let mut engine = engine(HALLOWEEN);
        let events = engine
            .apply(
                &ThemeCommand::PreviewTheme {
                    name: ThemeName::new("Halloween").expect("name"),
                },
                Instant::now(),
            )
            .expect("preview");
        assert!(matches!(events.as_slice(), [DomainEvent::ThemePreviewed { .. }]));
        assert!(engine.snapshot().current_theme.is_none());
    }

    #[test]
    fn reload_picks_up_a_new_theme() {
        let dir = std::env::temp_dir().join(format!("theme-manager-reload-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("mkdir");
        std::fs::write(dir.join("config.toml"), "default_theme = \"Smearor\"\n").expect("config");
        std::fs::write(dir.join("themes.toml"), SYSTEM_THEME).expect("themes");
        let state_path = dir.join("state.json");
        let mut engine = Engine::load(dir.join("config.toml"), None, Some(state_path)).expect("load");
        std::fs::write(dir.join("themes.toml"), format!("{SYSTEM_THEME}\n{HALLOWEEN}")).expect("extend themes");
        let events = engine.apply(&ThemeCommand::Reload, Instant::now()).expect("reload");
        assert!(matches!(events.as_slice(), [DomainEvent::ConfigReloaded]));
        assert!(engine.plan(&ThemeName::new("Halloween").expect("name")).is_ok());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
