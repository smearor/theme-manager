//! GraphQL interface for the theme-manager daemon.
//!
//! [`build_schema`] wires [`QueryRoot`]/[`MutationRoot`]/[`SubscriptionRoot`]
//! around the runtime's [`theme_manager_runtime::ThemeManagerHandle`];
//! [`serve`] exposes the schema over axum - `POST /graphql` for queries and
//! mutations (Bearer-token guarded), `GET /graphql` upgrades to
//! `graphql-transport-ws` for subscriptions (`connection_init` payload
//! auth), `GET /` serves GraphiQL.
//!
//! Mutations confirm against the matching `DomainEvent` - `setTheme`
//! resolves only once `ThemeApplied` reports the complete provider
//! rollout (§2.3's two-stage path), never on the early `ThemeChanged`.
//!
//! The checked-in `schema.graphql` is the wire contract; regenerate it
//! via `cargo run -p theme-manager-graphql --bin export_schema` - a
//! snapshot test in [`serve`] keeps code and document in sync.

mod api;
mod error;
mod graphql_interface;
mod schema;
mod serve;

pub use api::Applied;
pub use api::EventFilter;
pub use api::EventKind;
pub use api::InterfaceAuth;
pub use api::ThemeEvent;
pub use error::GraphqlError;
pub use graphql_interface::GraphqlInterface;
pub use schema::MutationRoot;
pub use schema::QueryRoot;
pub use schema::SubscriptionRoot;
pub use serve::build_schema;
pub use serve::serve;

/// The assembled schema type - shared by [`serve`], the
/// `export-schema` binary and tests.
pub type ThemeManagerSchema = async_graphql::Schema<QueryRoot, MutationRoot, SubscriptionRoot>;
