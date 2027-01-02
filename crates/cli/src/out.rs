//! Output rendering - tabular/text by default, `--json` switches
//! every printer to a pretty JSON document.

use crate::error::CliError;
use serde::Serialize;
use theme_manager_client::Applied;
use theme_manager_client::ThemeEvent;
use theme_manager_model::ApplyPlan;
use theme_manager_model::DomainEvent;
use theme_manager_model::EffectiveMode;
use theme_manager_model::ProviderStatus;
use theme_manager_model::ThemeInfo;
use theme_manager_model::ThemeSnapshot;

/// Prints `value` as pretty JSON for `--json` output.
pub(crate) fn json(value: &impl Serialize) -> Result<(), CliError> {
    println!("{}", serde_json::to_string_pretty(value)?);
    Ok(())
}

/// One row per theme: name, preferred mode, provider keys, follow
/// opt-in, description.
pub(crate) fn themes(themes: &[ThemeInfo]) {
    println!("{:<24} {:<8} {:<28} {:<6} DESCRIPTION", "NAME", "MODE", "PROVIDERS", "FOLLOW");
    for theme in themes {
        let providers = theme
            .providers
            .iter()
            .map(|provider| format!("{provider:?}").to_lowercase())
            .collect::<Vec<_>>()
            .join(",");
        println!(
            "{:<24} {:<8} {:<28} {:<6} {}",
            theme.name,
            format!("{:?}", theme.mode).to_lowercase(),
            providers,
            if theme.follow_enabled { "on" } else { "off" },
            theme.description,
        );
    }
}

/// One detail block per theme - all `ThemeInfo` fields, for
/// `list --verbose` (the §3.6 theme-detail row).
pub(crate) fn themes_verbose(themes: &[ThemeInfo]) {
    for theme in themes {
        println!("{}", theme.name);
        println!("  description: {}", theme.description);
        println!("  mode:        {}", format!("{:?}", theme.mode).to_lowercase());
        let providers = theme
            .providers
            .iter()
            .map(|provider| format!("{provider:?}").to_lowercase())
            .collect::<Vec<_>>()
            .join(", ");
        println!("  providers:   {providers}");
        println!("  follow:      {}", if theme.follow_enabled { "on" } else { "off" });
        if let Some(icon) = &theme.preview_icon {
            println!("  icon:        {icon}");
        }
        if let Some(path) = &theme.preview_image_path {
            println!("  image:       {}", path.display());
        }
        println!();
    }
}

/// The `current` output: active theme plus the resolved effective
/// mode.
pub(crate) fn current(current: Option<&ThemeInfo>, effective_mode: EffectiveMode) {
    match current {
        Some(theme) => println!(
            "{} ({}, effective: {})",
            theme.name,
            format!("{:?}", theme.mode).to_lowercase(),
            effective_mode_name(effective_mode)
        ),
        None => println!("no theme applied (effective: {})", effective_mode_name(effective_mode)),
    }
}

/// The full snapshot: current line plus per-target participation and
/// the last rollout summary.
pub(crate) fn snapshot(snapshot: &ThemeSnapshot) {
    println!("themes:    {}", snapshot.themes.len());
    println!("current:   {}", snapshot.current_theme.as_ref().map(ToString::to_string).unwrap_or_else(|| "-".into()));
    println!("mode:      {}", effective_mode_name(snapshot.effective_mode));
    println!("follow:    {}", if snapshot.follow_enabled { "on" } else { "off" });
    if !snapshot.targets.is_empty() {
        println!("targets:");
        for target in &snapshot.targets {
            let configured = target.configured_mode.map(|mode| mode.to_string()).unwrap_or_else(|| "-".into());
            let reported = target.reported_mode.map(|mode| mode.to_string()).unwrap_or_else(|| "-".into());
            println!(
                "  {:<28} configured={:<9} reported={:<9} effective={}",
                target.label, configured, reported, target.effective_mode
            );
        }
    }
    if let Some(report) = &snapshot.last_apply {
        println!("last apply: {}", report.theme);
        for step in &report.reports {
            println!("  {}: {} - {}", step.provider, status_name(step.status), step.detail);
        }
    }
}

/// The `preview` output: theme, resolved mode and one line per
/// planned provider step.
pub(crate) fn plan(plan: &ApplyPlan) {
    println!("{} (effective: {})", plan.theme, effective_mode_name(plan.effective_mode));
    for step in &plan.steps {
        let kind = serde_json::to_value(&step.payload)
            .ok()
            .and_then(|value| value.get("kind").and_then(|kind| kind.as_str()).map(str::to_owned))
            .unwrap_or_else(|| "?".into());
        println!("  {}: {}", step.provider, kind);
    }
}

/// The mutation confirmation: one line per provider report when the
/// event carried a rollout, else the event kind; always the post-state
/// line.
pub(crate) fn applied(verb: &str, applied: &Applied) {
    match &applied.event {
        Some(ThemeEvent::Domain(DomainEvent::ThemeApplied { theme, report })) => {
            println!("{verb}: {theme} applied");
            for step in &report.reports {
                println!("  {}: {} - {}", step.provider, status_name(step.status), step.detail);
            }
        }
        Some(ThemeEvent::Domain(event)) => println!("{verb}: {}", event_name(event)),
        Some(ThemeEvent::Lagged { skipped }) => println!("{verb}: confirmed (lagged {skipped})"),
        None => println!("{verb}: confirmed"),
    }
}

/// One `watch` line per event: `KIND summary`.
pub(crate) fn event(event: &ThemeEvent) {
    match event {
        ThemeEvent::Domain(domain) => println!("{} {}", event_name(domain), event_summary(domain)),
        ThemeEvent::Lagged { skipped } => println!("LAGGED skipped={skipped}"),
    }
}

/// The event's `SCREAMING_SNAKE_CASE` kind name.
fn event_name(event: &DomainEvent) -> &'static str {
    match event {
        DomainEvent::ThemeChanged { .. } => "THEME_CHANGED",
        DomainEvent::ThemeApplied { .. } => "THEME_APPLIED",
        DomainEvent::ThemePreviewed { .. } => "THEME_PREVIEWED",
        DomainEvent::TargetModeChanged { .. } => "TARGET_MODE_CHANGED",
        DomainEvent::FollowDerived { .. } => "FOLLOW_DERIVED",
        DomainEvent::FollowToggled { .. } => "FOLLOW_TOGGLED",
        DomainEvent::ConfigReloaded => "CONFIG_RELOADED",
        DomainEvent::ProviderUnavailable { .. } => "PROVIDER_UNAVAILABLE",
        DomainEvent::StyleOverrideObserved { .. } => "STYLE_OVERRIDE_OBSERVED",
    }
}

/// The event's payload summary for the `watch` line.
fn event_summary(event: &DomainEvent) -> String {
    match event {
        DomainEvent::ThemeChanged { theme } => theme.to_string(),
        DomainEvent::ThemeApplied { theme, report } => format!("{theme} reports={}", report.reports.len()),
        DomainEvent::ThemePreviewed { theme, plan } => format!("{theme} steps={}", plan.steps.len()),
        DomainEvent::TargetModeChanged { target, mode } => format!("{target} {mode}"),
        DomainEvent::FollowDerived { wallpaper, .. } => format!("wallpaper={wallpaper}"),
        DomainEvent::FollowToggled { enabled } => format!("enabled={enabled}"),
        DomainEvent::ConfigReloaded => String::new(),
        DomainEvent::ProviderUnavailable { provider } => provider.to_string(),
        DomainEvent::StyleOverrideObserved { label, .. } => label.to_string(),
    }
}

/// The `EffectiveMode` wire name (`dark`/`light`).
fn effective_mode_name(mode: EffectiveMode) -> &'static str {
    match mode {
        EffectiveMode::Dark => "dark",
        EffectiveMode::Light => "light",
    }
}

/// The `ProviderStatus` wire name.
fn status_name(status: ProviderStatus) -> &'static str {
    match status {
        ProviderStatus::Applied => "applied",
        ProviderStatus::Unavailable => "unavailable",
        ProviderStatus::Failed => "failed",
    }
}
