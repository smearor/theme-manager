//! Typed GraphQL client for the theme-manager daemon.
//!
//! [`ThemeManagerClient`] covers the full schema surface: the four
//! queries, all six mutations and the `themeEvents`/`stateChanged`
//! subscriptions, typed end to end - model types in, model types
//! out. Documents are built by `cynic` fragments checked against
//! `crates/graphql/schema.graphql` at compile time (no hand-written
//! query strings); subscriptions run over the `graphql-transport-ws`
//! protocol on a raw `tokio-tungstenite` socket.
//!
//! Authentication mirrors the daemon: a Bearer token resolved from
//! an explicit value / `client.toml` /
//! `$XDG_RUNTIME_DIR/theme-manager/auth.token` (in that order) rides
//! on the HTTP header and the WS `connection_init` payload.
//!
//! # Quickstart
//!
//! ```no_run
//! use theme_manager_client::ThemeManagerClient;
//! use theme_manager_client::ClientError;
//!
//! # async fn example() -> Result<(), ClientError> {
//! let client = ThemeManagerClient::new_default()?;
//! for theme in client.list_themes().await? {
//!     println!("{} - {}", theme.name, theme.description);
//! }
//! # Ok(())
//! # }
//! ```

mod applied;
mod client;
mod config;
mod endpoint;
mod error;
mod event;
mod mutations;
mod queries;
mod subscriptions;
mod wire;
mod ws;

pub use applied::Applied;
pub use client::ThemeManagerClient;
pub use config::ClientConfig;
pub use endpoint::Endpoint;
pub use error::ClientError;
pub use event::EventKind;
pub use event::ThemeEvent;
/// The daemon's Bearer token type - resolved via
/// `ClientToken::resolve`, sent as `Authorization: Bearer` and as the
/// WS `connection_init` `authToken`.
pub use smearor_commons_daemon::ClientToken;
pub use subscriptions::theme_events::ThemeEventsFilter;
/// Model types consumed and returned by the client - re-exported so
/// callers don't need a second `theme-manager-model` dependency for
/// the common cases (`ThemeInfo`, `ApplyReport`, `ThemeSnapshot`,
/// ...).
pub use theme_manager_model as model;
