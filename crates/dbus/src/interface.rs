//! `#[interface]` impl for [`ThemeManagerService`] -
//! `io.smearor.ThemeManager1`: the §9 methods mirroring the GraphQL
//! mutations, the snapshot properties (`CurrentTheme`,
//! `AvailableThemes`, `EffectiveMode`, `FollowEnabled`, `Targets`) and
//! the `ThemeChanged`/`ThemeApplied`/`FollowDerived` signals plus the
//! synthetic `ThemeEventsLagged` notice.
//!
//! `aa{sv}`/`a{ss}` shapes come from [`crate::wire`]; enums travel as
//! their `Display`/`FromStr` strings, `ThemeName`/`Label` parse at the
//! boundary into `InvalidArgs` on failure.

use std::collections::HashMap;
use std::str::FromStr;
use theme_manager_model::DomainEvent;
use theme_manager_model::Label;
use theme_manager_model::StyleMode;
use theme_manager_model::ThemeCommand;
use theme_manager_model::ThemeName;
use zbus::fdo;
use zbus::interface;
use zbus::object_server::SignalEmitter;

use crate::DbusError;
use crate::service::ThemeManagerService;
use crate::wire::targets_map;
use theme_manager_model::SvDict;

#[interface(name = "io.smearor.ThemeManager1")]
impl ThemeManagerService {
    /// `ThemeInfo` dicts of all configured themes - `name`,
    /// `description`, `mode`, `preview_icon`, `preview_image_path`,
    /// `providers`, `follow_enabled`.
    async fn list_themes(&self) -> Vec<SvDict> {
        self.handle().snapshot().themes.iter().map(SvDict::from).collect()
    }

    /// The `ThemeInfo` dict of theme `name` - `InvalidArgs` on an
    /// unknown name.
    async fn describe_theme(&self, name: &str) -> fdo::Result<SvDict> {
        let name = ThemeName::new(name).map_err(|error| DbusError::InvalidArgument(error.to_string()))?;
        self.handle()
            .snapshot()
            .themes
            .iter()
            .find(|info| info.name == name)
            .map(SvDict::from)
            .ok_or_else(|| DbusError::InvalidArgument(format!("unknown theme '{name}'")).into())
    }

    /// The active theme's name - `''` when none has been applied yet.
    async fn get_theme(&self) -> String {
        self.handle().snapshot().current_theme.map(|name| name.to_string()).unwrap_or_default()
    }

    /// Rolls theme `name` out over all providers - returns after
    /// `ThemeApplied`, so a successful call means the complete
    /// provider rollout ran.
    async fn set_theme(&self, name: &str) -> fdo::Result<()> {
        let name = ThemeName::new(name).map_err(|error| DbusError::InvalidArgument(error.to_string()))?;
        self.handle().apply_theme(name).await.map_err(DbusError::from)?;
        Ok(())
    }

    /// The `ApplyPlan` dict of theme `name` (`theme`,
    /// `effective_mode`, `steps`) without applying it.
    async fn preview_theme(&self, name: &str) -> fdo::Result<SvDict> {
        let name = ThemeName::new(name).map_err(|error| DbusError::InvalidArgument(error.to_string()))?;
        let matches = {
            let name = name.clone();
            move |event: &DomainEvent| matches!(event, DomainEvent::ThemePreviewed { theme, .. } if theme == &name)
        };
        let confirmed = self
            .handle()
            .send_confirmed(ThemeCommand::PreviewTheme { name }, matches)
            .await
            .map_err(DbusError::from)?;
        match confirmed.event {
            Some(DomainEvent::ThemePreviewed { plan, .. }) => Ok(SvDict::from(&plan)),
            _ => Err(DbusError::EngineRejected("preview produced no plan".to_string()).into()),
        }
    }

    /// Sets the `StyleMode` of the target under `label` - `mode` is
    /// `none`, `fixed`, `remember` or `follow`. Confirmed on the
    /// matching `TargetModeChanged`.
    async fn set_target_mode(&self, label: &str, mode: &str) -> fdo::Result<()> {
        let target = Label::new(label).map_err(|error| DbusError::InvalidArgument(error.to_string()))?;
        let mode = StyleMode::from_str(mode).map_err(|error| DbusError::InvalidArgument(error.to_string()))?;
        let matches = {
            let target = target.clone();
            move |event: &DomainEvent| matches!(event, DomainEvent::TargetModeChanged { target: changed, .. } if changed == &target)
        };
        self.handle()
            .send_confirmed(ThemeCommand::SetTargetMode { target, mode }, matches)
            .await
            .map_err(DbusError::from)?;
        Ok(())
    }

    /// Clears the named-color overrides of the target under `label` -
    /// confirmed by the command ack; the `Targets` property change
    /// carries the effect.
    async fn clear_target_overrides(&self, label: &str) -> fdo::Result<()> {
        let target = Label::new(label).map_err(|error| DbusError::InvalidArgument(error.to_string()))?;
        self.handle()
            .send_confirmed(ThemeCommand::ClearTargetOverrides { target }, |_| false)
            .await
            .map_err(DbusError::from)?;
        Ok(())
    }

    /// Reloads `config.toml` and `themes.toml` - confirmed on
    /// `ConfigReloaded`; property changes ride `PropertiesChanged`.
    async fn reload(&self) -> fdo::Result<()> {
        self.handle().reload().await.map_err(DbusError::from)?;
        Ok(())
    }

    /// The active theme's name - same value `GetTheme` returns.
    #[zbus(property)]
    async fn current_theme(&self) -> String {
        self.get_theme().await
    }

    /// The configured theme names.
    #[zbus(property)]
    async fn available_themes(&self) -> Vec<String> {
        self.handle().snapshot().theme_names().iter().map(ThemeName::to_string).collect()
    }

    /// The resolved dark/light of the last apply - `dark` or `light`.
    #[zbus(property)]
    async fn effective_mode(&self) -> String {
        self.handle().snapshot().effective_mode.to_string()
    }

    /// Whether the follow pipeline is enabled globally.
    #[zbus(property)]
    async fn follow_enabled(&self) -> bool {
        self.handle().snapshot().follow_enabled
    }

    /// Write side of `FollowEnabled` - same semantics as the
    /// `SetFollowEnabled` method.
    #[zbus(property)]
    async fn set_follow_enabled(&self, enabled: bool) -> fdo::Result<()> {
        self.set_follow(enabled).await
    }

    /// The target table `label → effective mode`.
    #[zbus(property)]
    async fn targets(&self) -> HashMap<String, String> {
        targets_map(&self.handle().snapshot().targets)
    }

    /// Switches the follow pipeline globally - confirmed on
    /// `FollowToggled`; `FollowEnabled` flips via `PropertiesChanged`.
    #[zbus(name = "SetFollowEnabled")]
    async fn set_follow(&self, enabled: bool) -> fdo::Result<()> {
        let matches = move |event: &DomainEvent| matches!(event, DomainEvent::FollowToggled { enabled: state } if *state == enabled);
        self.handle()
            .send_confirmed(ThemeCommand::SetFollowEnabled { enabled }, matches)
            .await
            .map_err(DbusError::from)?;
        Ok(())
    }

    /// The active theme changed - fires before the provider rollout
    /// of `SetTheme` starts; `ThemeApplied` closes it.
    #[zbus(signal)]
    pub async fn theme_changed(emitter: &SignalEmitter<'_>, theme: &str) -> zbus::Result<()>;

    /// A theme rollout completed - `report` is the `ApplyReport`
    /// `a{sv}` (`theme` + `reports` of `provider`/`status`/`detail`).
    #[zbus(signal)]
    pub async fn theme_applied(emitter: &SignalEmitter<'_>, theme: &str, report: SvDict) -> zbus::Result<()>;

    /// A wallpaper hint derived named colors onto follow targets -
    /// `colors` is `a{ss}` of `name → #rrggbb`.
    #[zbus(signal)]
    pub async fn follow_derived(emitter: &SignalEmitter<'_>, colors: HashMap<String, String>) -> zbus::Result<()>;

    /// The event broadcast lagged - `skipped` events were dropped and
    /// subscribers should re-read the properties. Synthetic interface
    /// event, not a `DomainEvent`.
    #[zbus(signal)]
    pub async fn theme_events_lagged(emitter: &SignalEmitter<'_>, skipped: u64) -> zbus::Result<()>;
}
