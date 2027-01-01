//! Prints the theme-manager schema's SDL to stdout - the wire contract
//! for codegen, docs and client-side document validation:
//!
//! ```sh
//! cargo run -p theme-manager-graphql --bin export_schema > schema.graphql
//! ```

use theme_manager_graphql::MutationRoot;
use theme_manager_graphql::QueryRoot;
use theme_manager_graphql::SubscriptionRoot;
use theme_manager_graphql::ThemeManagerSchema;

/// Entry point - builds the schema (no `ThemeManagerHandle` needed,
/// only resolvers consume it) and prints its SDL.
fn main() {
    let schema = ThemeManagerSchema::build(QueryRoot, MutationRoot, SubscriptionRoot).finish();
    println!("{}", schema.sdl());
}
