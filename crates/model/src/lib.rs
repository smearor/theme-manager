//! `theme-manager-model` - the domain vocabulary of `theme-managerd`:
//! `Theme` with its `ThemeFragment`s, `StyleMode` participation per
//! target, `ThemeCommand` inputs, `DomainEvent` outputs and the
//! `ThemeSnapshot` watch projection.
//!
//! Pure `std` core: serialization lives in unconditional `serde`
//! derives; transport/schema integrations (`async-graphql`, `cynic`,
//! `schemars`) are feature gates named after their dependency.

// The Style1 wire vocabulary is shared, not duplicated: `ColorScheme`
// and `NamedColors` are re-exported so consumers bind to the same
// types `smearor-theme` and `process-managerd` speak.
pub use smearor_theme_model::ColorScheme;
pub use smearor_theme_model::NamedColors;
