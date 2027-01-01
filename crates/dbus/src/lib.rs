//! D-Bus interface for the theme manager.
//!
//! Serves `io.smearor.ThemeManager1` at `/io/smearor/ThemeManager` on
//! the session bus under a configurable well-known name
//! ([`BUS_NAME`] by default): methods mirror the GraphQL mutations
//! (`ListThemes`, `DescribeTheme`, `GetTheme`, `SetTheme`,
//! `PreviewTheme`, `SetTargetMode`, `ClearTargetOverrides`,
//! `SetFollowEnabled`, `Reload`), properties project the snapshot
//! (`CurrentTheme`, `AvailableThemes`, `EffectiveMode`,
//! `FollowEnabled`, `Targets`) and signals carry the domain events
//! (`ThemeChanged`, `ThemeApplied`, `FollowDerived`) plus
//! `PropertiesChanged` on every snapshot diff.
//!
//! No token authentication - the session bus is already scoped to the
//! owning user. [`serve`] runs the service; the daemon spawns it on
//! the shared tokio runtime next to the GraphQL interface.

mod dbus_interface;
mod error;
mod interface;
mod serve;
mod service;
mod signals;
mod wire;

pub use dbus_interface::DbusInterface;
pub use error::DbusError;
pub use serve::BUS_NAME;
pub use serve::OBJECT_PATH;
pub use serve::serve;
pub use service::ThemeManagerService;
