//! cynic schema bindings for the GraphQL client - `use_schema!`
//! generates the `schema` module (type markers plus the
//! `variable::Variable` trait) from the checked-in SDL.
//!
//! The impls below tie the scalar newtypes to their schema markers:
//! serde already uses the schema's vocabulary (string scalars), so
//! `impl_scalar!` is enough and no conditional serde impl can
//! diverge under feature unification.

/// Schema types generated from `crates/graphql/schema.graphql` -
/// every `#[cynic(schema_module = ...)]` derive resolves against it
/// (re-exported as `crate::schema`, cynic's default lookup path).
pub mod schema {
    cynic::use_schema!("../graphql/schema.graphql");
}

cynic::impl_scalar!(crate::Label, schema::Label);
cynic::impl_scalar!(crate::ThemeName, schema::ThemeName);
cynic::impl_scalar!(crate::WallpaperId, schema::WallpaperId);
