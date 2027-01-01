//! The `Engine` state machine and its state clusters.

mod commands;
mod derivation;
#[allow(clippy::module_inception)]
mod engine;
mod follow;
mod rollout;
mod sources;
mod targets;

pub use engine::Engine;
