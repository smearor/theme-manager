//! Command-line interface of `theme-managerd`.

mod args;
mod commands;
mod service_action;

pub use args::Args;
pub use commands::Commands;
pub use service_action::ServiceAction;
