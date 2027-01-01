//! Domain-value validation (§8.4).
//!
//! Model types implement [`Validation`] in their own module; impls
//! for foreign vocabulary types (`NamedColors` from
//! `smearor-theme-model`) live here. Callers run
//! `value.validate(&context)`; violations surface as
//! [`ModelError`](crate::ModelError)s.

mod named_colors;

use crate::ModelError;

/// Validates a domain value against its invariants.
///
/// `Context` carries the enclosing entity's name for error
/// diagnostics ("theme 'Halloween'", "target 'apps'") - types that
/// name themselves ([`Theme`](crate::Theme)) use `()`.
pub trait Validation {
    /// The diagnostic context type.
    type Context: ?Sized;

    /// Runs the checks; violations surface as [`ModelError`]s.
    fn validate(&self, context: &Self::Context) -> Result<(), ModelError>;
}
