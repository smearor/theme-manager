# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Fixed

### Changed

- `InterfaceAuth` is a re-export of `smearor-commons-daemon`'s shared
  type now - constructed via `InterfaceAuth::bearer(token)`/`open()`;
  `remote_mutation`/`allowed_commands` stay `None`/empty until the
  mutation policy is adopted.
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

- `--migrate-themes OLD.toml` (§4.1): one-shot conversion of a
  launcher-era `themes.toml` (`css_files_*` + `[themes.colors.*]`
  5-slot colors + `wallpaper_theme`) into the new schema - CSS files
  are materialized under `themes/` next to the output (several files
  concatenated), `colors` becomes `palette` (merged at apply as
  `theme_color_1..5`), `wallpaper_theme` becomes `scene` flagged for
  manual review. Writes to the resolved themes path
  (`--themes` > `config.themes_path` > config-dir sibling) and
  round-trip-proves the output through `ThemesFile`.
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
- `crates/graphql` (Phase 3.1): the axum/async-graphql interface.
  Queries `themes`/`theme`/`snapshot`/`current` project the snapshot;
  mutations confirm through `send_confirmed` - `setTheme` resolves on
  `ThemeApplied` (the full provider rollout), `previewTheme` returns
  the `ApplyPlan` without applying, `setTargetMode`/
  `setFollowEnabled`/`clearTargetOverrides`/`reload` confirm on their
  events. Subscriptions stream `themeEvents(kinds)` (broadcast
  lag → synthetic `LAGGED` event) and `stateChanged` (snapshot
  watch). `GET /` serves GraphiQL, `POST /graphql` is Bearer-guarded,
  `GET /graphql` upgrades to `graphql-transport-ws` with
  `connection_init` `authToken` auth. The checked-in
  `schema.graphql` is regenerated via `--bin export_schema` and
  guarded by an SDL diff test.
- `theme-managerd --graphql-listen`: binds the GraphQL endpoint;
  the ephemeral `AuthToken` (64-hex, mode 0600) is written to
  `$XDG_RUNTIME_DIR/theme-manager/auth.token` for interface clients.
- `crates/dbus` (Phase 3.2): `io.smearor.ThemeManager1` on the
  session bus (zbus 6) under the `--dbus NAME` flag's well-known
  name at `/io/smearor/ThemeManager`. Methods mirror the GraphQL
  mutations - `ListThemes`/`DescribeTheme` return the `a{sv}`
  `ThemeInfo` dicts, `SetTheme` confirms on `ThemeApplied`,
  `PreviewTheme` returns the `ApplyPlan` dict, `SetTargetMode`/
  `ClearTargetOverrides`/`SetFollowEnabled`/`Reload` confirm on
  their events. Properties `CurrentTheme`/`AvailableThemes`/
  `EffectiveMode`/`FollowEnabled` (rw)/`Targets` project the
  snapshot with `PropertiesChanged` emitted per snapshot diff;
  signals `ThemeChanged`, `ThemeApplied(report)` and
  `FollowDerived(colors)` forward the domain events, the synthetic
  `ThemeEventsLagged` reports broadcast drops. `ProviderStatus`
  gained `Display`/`FromStr` for the string wire vocabulary;
  `BusName` (validated well-known name, lives in
  `smearor-commons-daemon` alongside `AuthToken`, re-exported via
  `theme-manager-model`) types the `--dbus NAME` override end to
  end - malformed names fail at clap parse. The `a{sv}` dict
  projections live in `theme-manager-model` as `SvDict` behind the
  new `zbus` feature gate (next to the `async-graphql`/`schemars`
  gates): `From<&ThemeInfo>`/`From<&ApplyPlan>`/`From<&ApplyReport>`
  build the wire dicts, `Type`/`Serialize` passthrough keeps the
  `a{sv}` signature. Both interface crates expose `DaemonInterface`
  adapters (`DbusInterface`/`GraphqlInterface` - commons
  `smearor-commons-daemon`): `spawn_interface` in `main` replaces
  the hand-rolled spawn-and-warn shells; a failed interface logs and
  the engine keeps running. The broadcast/`watch` forwarding shell
  moved to commons too: `ThemeManagerService` implements
  `EventSink` + `SnapshotDiff`, `run_on` delegates to the
  `run_with_snapshots` default driver - the per-crate
  `emit_signal`/`emit_lagged`/`emit_properties_changed` free
  functions are trait methods now. `send_command`/`try_send_command`
  delegate to commons' new
  `RuntimeHandle::send_enveloped`/`try_send_enveloped` - the
  `CommandEnvelope` wrap/unwrap lives in `smearor-commons-daemon`.
- `theme-manager-model`'s `async-graphql` feature now carries the
  projection derives: `Enum` on `ProviderStatus`/`EffectiveMode`/
  `ProviderName`/`ThemeMode`, `SimpleObject` on `ApplyPlan`/
  `ProviderReport`/`TargetStatus`/`ThemeSnapshot`/`ApplyReport`/
  `PlannedApply`/`ThemeInfo` (with `Json<ResolvedFragment>` payload),
  `scalar!` on `Label`/`WallpaperId`/`ThemeName` (named SDL scalars
  over the string wire form).
- `crates/mcp` (Phase 3.3): the rmcp interface. Eight tools in three
  topic `#[tool_router]`s mirror the `ThemeCommand` surface -
  `theme_list`/`theme_get` project the snapshot's `ThemeInfo`s,
  `theme_set` resolves on `ThemeApplied` and returns the pretty-JSON
  `ApplyReport`, `theme_get` takes an optional `name` (the current
  theme when omitted - §3.6 serves both rows through one tool),
  `theme_preview` returns the `ApplyPlan` without
  applying, `theme_set_target_mode`/`theme_clear_target_overrides`/
  `theme_set_follow`/`theme_reload` confirm through
  `send_confirmed` (event-less commands return an `Applied`
  projection - `Option<DomainEvent>` + settled `ThemeSnapshot` -
  matching the GraphQL `Applied` type). Args use the domain types
  (`ThemeName`/`Label`/`StyleMode`) behind the model's `schemars`
  gate. `theme://config`/`theme://themes` resources serve the
  resolved `config.toml`/`themes.toml` read-only (`Engine::
  source_paths` snapshots the `Sources` paths before the engine
  moves into the runtime; mutations go through tools only).
  `serve_stdio` speaks MCP on stdin/stdout, `serve_http`/`spawn_http`
  serve the streamable-HTTP transport on `/mcp` under commons'
  `bearer_auth` middleware - the rmcp `Host` allowlist auto-extends
  to the local interface IPs on wildcard binds. `McpInterface`
  adapts to `spawn_interface`; `check_policy` gates every mutating
  tool on the shared `InterfaceAuth`.
- `theme-managerd --mcp-listen`: binds the MCP endpoint, sharing
  the interface `AuthToken` with GraphQL.
- `crates/client` (Phase 3.4): the cynic-based GraphQL client.
  `ThemeManagerClient` covers the full schema surface - queries
  `list_themes`/`describe_theme`/`snapshot`/`current_theme`,
  mutations `set_theme`/`preview_theme`/`set_target_mode`/
  `set_follow_enabled`/`clear_target_overrides`/`reload`,
  subscriptions `subscribe_events`/`state_changes` (each in a
  single-connection `_stream` variant and a reconnecting variant
  with 250 ms→5 s backoff). cynic fragments
  checked against `crates/graphql/schema.graphql` at compile time
  are selection markers only; the `wire/` types decode the
  camelCase/`SCREAMING_SNAKE_CASE` responses and convert into model
  types (the model's own serde names are snake_case/lowercase -
  `Applied`, `ThemeEvent` reconstructed from the flattened wire
  shape). `theme-manager-model`'s `cynic` feature carries
  `use_schema!` + `impl_scalar!` for `ThemeName`/`Label`/
  `WallpaperId`; enums bind via client-local `*Wire` types (the
  orphan rule covers `StyleMode`). Transports: reqwest for
  query/mutation, `graphql-ws-client` over raw `tokio-tungstenite`
  for subscriptions. Auth resolves through commons `ClientToken`
  (explicit → `~/.config/theme-manager/client.toml` →
  `$XDG_RUNTIME_DIR/theme-manager/auth.token`), riding as
  `Authorization: Bearer` and WS `connection_init` `authToken`.
- `crates/cli` (Phase 3.5): `theme-ctl`, the clap-derive remote
  control on `theme-manager-client`. One subcommand per schema
  field - `list`/`current`/`snapshot` (queries; `list -v` prints
  the per-theme detail blocks, `current -v` the full projection),
  `set`/`preview`/`mode`/`follow`/`clear`/`reload` (mutations, confirmed
  on their events with the `Applied` projection printed per
  provider), `watch`/`watch-state` (subscriptions: `KIND summary`
  lines resp. repeated snapshots until Ctrl+C). `--json` switches
  every printer to a pretty JSON document (`Applied`/`ThemeEvent`
  gained `Serialize` for it); the workspace `clap` gained the `env`
  feature. Global flags `--endpoint` (`THEME_MANAGER_ENDPOINT`,
  default `http://127.0.0.1:7280/graphql`) and `--token`
  (`THEME_MANAGER_TOKEN` - for remote daemons; locally
  `client.toml`/the runtime-dir token resolve automatically).
  `shell-completions print|install` generates bash/zsh/fish
  scripts from the clap tree locally; a `debug_assert` test pins
  the command tree.
- §3.7 interface test suites: `graphql` in-process schema tests
  (query projections, `setTheme` event+flip, `previewTheme`,
  `themeEvents` filter, `stateChanged` seed, `BAD_USER_INPUT`
  extensions), `mcp` tool/`Parameters`/`CallToolResult` tests plus
  the `remote_mutation = "off"` rejection path and default
  `ThemeResources`, `dbus` method→command→event + property tests
  (the `PropertiesChanged` diff extracted into the pure
  `changed_properties` helper - `emit_properties_changed` iterates
  it now), `client` round-trips against a real `serve` testserver
  (query/mutation, subscription reception, bearer
  accepted/rejected paths) and `cli` golden-output runs of
  `CARGO_BIN_EXE_theme-ctl` per subcommand incl. `--json`,
  endpoint and `--token` error paths.
