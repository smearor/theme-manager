//! `theme-manager-model` - the domain vocabulary of `theme-managerd`:
//! `Theme` with its `ThemeFragment`s, `StyleMode` participation per
//! target, `ThemeCommand` inputs, `DomainEvent` outputs and the
//! `ThemeSnapshot` watch projection.
//!
//! Pure `std` core: serialization lives in unconditional `serde`
//! derives; transport/schema integrations (`async-graphql`, `cynic`,
//! `schemars`) are feature gates named after their dependency.

mod apply;
mod command;
#[cfg(feature = "cynic")]
mod cynic_schema;
mod error;
mod event;
mod provider;
mod snapshot;
mod target;
mod theme;
mod validation;

#[cfg(feature = "zbus")]
mod sv_dict;

pub use apply::ApplyContext;
pub use apply::ApplyPlan;
pub use apply::ApplyReport;
pub use apply::EffectiveMode;
pub use apply::PendingApply;
pub use apply::PlannedApply;
pub use apply::ProviderReport;
pub use apply::ProviderStatus;
pub use apply::ResolvedFragment;
pub use command::ThemeCommand;
pub use error::ModelError;
pub use event::DomainEvent;
pub use provider::ProviderName;
pub use provider::ThemeProvider;
pub use snapshot::ThemeSnapshot;
pub use target::Label;
pub use target::StyleMode;
pub use target::TargetStatus;
pub use target::ThemeTarget;
pub use theme::DualMode;
pub use theme::FollowConfig;
pub use theme::HyprlandFragment;
pub use theme::HyprlandSet;
pub use theme::PaletteHint;
pub use theme::PlaylistId;
pub use theme::PortalFragment;
pub use theme::SceneId;
pub use theme::StyleFragment;
pub use theme::StyleSet;
pub use theme::StylesheetSource;
pub use theme::Theme;
pub use theme::ThemeColorSlot;
pub use theme::ThemeFragment;
pub use theme::ThemeInfo;
pub use theme::ThemeMode;
pub use theme::ThemeName;
pub use theme::ThemePalette;
pub use theme::WallpaperFragment;
pub use theme::WallpaperId;
pub use validation::Validation;

#[cfg(feature = "cynic")]
pub use cynic_schema::schema;
#[cfg(feature = "zbus")]
pub use sv_dict::SvDict;

// The Style1 wire vocabulary is shared, not duplicated: `ColorScheme`,
// `NamedColors` and `StyleProperty` are re-exported so consumers bind
// to the same types `smearor-theme` and `process-managerd` speak.
pub use smearor_commons_daemon::BusName;
pub use smearor_theme_model::ColorScheme;
pub use smearor_theme_model::NamedColors;
pub use smearor_theme_model::StyleProperty;
