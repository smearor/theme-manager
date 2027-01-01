# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Fixed

### Changed

- `ApplyTheme` is a two-stage runtime command now (§2.3): the engine
  contributes `begin_apply`/`apply_context`/`record_report`, the
  runtime executes the plan through the `ProviderRegistry` between
  `ThemeChanged` and `ThemeApplied`; `Engine::apply` rejects it with
  `EngineError::ApplyThemeIsOrchestrated`.
- `StyleMode` is a re-export of the canonical
  `smearor_theme_model::StyleMode` now - the Phase-2 migration the
  local copy announced. The apply-time mappings moved onto the
  types: `From<EffectiveMode> for ColorScheme`,
  `StyleSet::named_colors_for` (the §4.2 merge),
  `StylesheetSource::resolve` (the apply-time `File` read). Only the
  `Label` → `process-manager-model::Label` conversion stays in
  `crates/providers/style/wire.rs` - the orphan rule plus the
  deliberate `theme-manager-model` ↔ `process-manager-model`
  boundary keep it at the edge.

### Added

- `crates/providers` (Phase 2.3): `ProviderRegistry` with parallel
  `apply_all` (per-step timeout), the real `StyleProvider` pushing
  `StyleSet`s through the process-manager GraphQL client
  (`set_named_colors`/`set_color_scheme`/`set_stylesheet`/
  `set_style_mode` per target, palette merged into `theme_color_1..5`,
  per-target overrides on top), plus `Hyprland`/`Wallpaper`/`Portal`
  stubs reporting `Unavailable`.
- `theme-managerd --apply THEME`: one-shot rollout mode that prints
  the `ApplyReport` on stdout and exits.
- `PendingApply`: `begin_apply`'s stage-1 product - the `ApplyPlan`
  still pending execution plus the `ThemeChanged` event the runtime
  publishes before it.
