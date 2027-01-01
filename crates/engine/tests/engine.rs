use smearor_theme_model::ColorScheme;
use smearor_theme_model::StyleProperty;
use std::path::PathBuf;
use std::time::Instant;
use theme_manager_engine::Engine;
use theme_manager_engine::EngineError;
use theme_manager_model::ApplyReport;
use theme_manager_model::DomainEvent;
use theme_manager_model::EffectiveMode;
use theme_manager_model::Label;
use theme_manager_model::ModelError;
use theme_manager_model::StyleMode;
use theme_manager_model::ThemeCommand;
use theme_manager_model::ThemeName;

/// The `tests/fixtures/` directory (§17.1.6).
fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

fn load_fixture(name: &str) -> Result<Engine, EngineError> {
    let dir = fixtures().join(name);
    let state_path = std::env::temp_dir().join(format!("theme-manager-fixture-{name}-{}.json", std::process::id()));
    Engine::load(dir.join("config.toml"), None, Some(state_path))
}

#[test]
fn valid_fixture_loads_and_snapshots() {
    let engine = load_fixture("valid").expect("valid fixture loads");
    let snapshot = engine.snapshot();
    assert_eq!(snapshot.themes.len(), 2);
    assert!(snapshot.follow_enabled);
    assert_eq!(snapshot.targets.len(), 3);
    let launcher = snapshot
        .targets
        .iter()
        .find(|target| target.label.as_str() == "smearor-swipe-launcher")
        .expect("launcher target");
    assert_eq!(launcher.effective_mode, StyleMode::Remember);
}

#[test]
fn duplicate_theme_name_is_rejected() {
    assert!(matches!(load_fixture("duplicate-theme-name"), Err(EngineError::DuplicateThemeName { .. })));
}

#[test]
fn unknown_fragment_key_is_rejected() {
    let error = load_fixture("unknown-fragment-key").err().expect("must fail");
    // The Theme wire shape rejects unknown provider keys at parse
    // time - a Model error surfaces from TOML conversion.
    assert!(matches!(error, EngineError::Parse(_)));
}

#[test]
fn unparsable_named_color_is_rejected() {
    assert!(matches!(load_fixture("bad-named-color"), Err(EngineError::Model(ModelError::InvalidNamedColor { .. }))));
}

#[test]
fn theme_without_fragments_is_rejected() {
    assert!(matches!(load_fixture("empty-fragments"), Err(EngineError::Model(ModelError::EmptyThemeFragments { .. }))));
}

#[test]
fn empty_hyprland_keywords_are_rejected() {
    assert!(matches!(
        load_fixture("vacuous-hyprland"),
        Err(EngineError::Model(ModelError::VacuousProviderFragment { .. }))
    ));
}

#[test]
fn schemeless_portal_fragment_is_rejected() {
    assert!(matches!(load_fixture("vacuous-portal"), Err(EngineError::Model(ModelError::VacuousProviderFragment { .. }))));
}

#[test]
fn unknown_default_theme_is_rejected() {
    assert!(matches!(load_fixture("unknown-default-theme"), Err(EngineError::UnknownDefaultTheme { .. })));
}

#[test]
fn duplicate_target_label_is_rejected() {
    assert!(matches!(load_fixture("duplicate-target-label"), Err(EngineError::DuplicateTargetLabel { .. })));
}

#[test]
fn apply_plan_resolves_light_fallback() {
    // Halloween carries dark-only fragments; a light apply falls
    // back to the dark sets (planner for_mode).
    let mut engine = load_fixture("valid").expect("load");
    engine
        .apply(
            &ThemeCommand::PortalColorSchemeChanged {
                scheme: ColorScheme::PreferLight,
            },
            Instant::now(),
        )
        .expect("scheme");
    let plan = engine.plan(&ThemeName::new("Halloween").expect("name")).expect("plan");
    // Halloween is mode = "dark" - the explicit mode wins over the scheme.
    assert_eq!(plan.effective_mode, EffectiveMode::Dark);
    let smearor = engine.plan(&ThemeName::new("Smearor").expect("name")).expect("plan");
    assert_eq!(smearor.effective_mode, EffectiveMode::Light);
    // Smearor has 4 fragments -> 4 steps in provider-name order.
    assert_eq!(smearor.steps.len(), 4);
    let providers: Vec<String> = smearor.steps.iter().map(|step| step.provider.as_str().to_string()).collect();
    assert_eq!(providers, vec!["hyprland", "portal", "style", "wallpaper"]);
}

#[test]
fn apply_persists_remember_state() {
    let dir = fixtures().join("valid");
    let state_path = std::env::temp_dir().join(format!("theme-manager-remember-{}.json", std::process::id()));
    let mut engine = Engine::load(dir.join("config.toml"), None, Some(state_path.clone())).expect("load");
    let pending = engine.begin_apply(&ThemeName::new("Halloween").expect("name")).expect("begin_apply");
    let report = ApplyReport {
        theme: pending.plan.theme.clone(),
        reports: Vec::new(),
        applied_at: Instant::now(),
    };
    engine.record_report(&pending.plan, report, Instant::now());
    let persisted = std::fs::read_to_string(&state_path).expect("state written");
    let state: serde_json::Value = serde_json::from_str(&persisted).expect("json");
    assert_eq!(state["current_theme"], "Halloween");
    // launcher (remember) + photo-book (follow) remembered; apps (fixed) not.
    let remembered = state["remembered"].as_object().expect("map");
    assert!(remembered.contains_key("smearor-swipe-launcher"));
    assert!(remembered.contains_key("photo-book"));
    assert!(!remembered.contains_key("apps"));
    // A fresh engine restores current_theme from state.json.
    let restored = Engine::load(dir.join("config.toml"), None, Some(state_path.clone())).expect("reload");
    assert_eq!(restored.snapshot().current_theme.as_ref().map(|name| name.as_str()), Some("Halloween"));
    let _ = std::fs::remove_file(&state_path);
}

#[test]
fn reported_none_mode_wins_over_config() {
    // A self-reported `none` can never be overridden (§6).
    let mut engine = load_fixture("valid").expect("load");
    let events = engine
        .apply(
            &ThemeCommand::TargetStyleObserved {
                label: Label::new("apps").expect("label"),
                property: StyleProperty::ThemeName(smearor_theme_model::ThemeName::new("adwaita")),
            },
            Instant::now(),
        )
        .expect("observed");
    assert!(matches!(events.as_slice(), [DomainEvent::StyleOverrideObserved { .. }]));
    let apps = engine
        .snapshot()
        .targets
        .into_iter()
        .find(|target| target.label.as_str() == "apps")
        .expect("apps");
    assert_eq!(apps.last_manual_write.as_deref(), Some("ThemeName"));
    assert_eq!(apps.configured_mode, Some(StyleMode::Fixed));
}
