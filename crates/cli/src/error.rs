//! `CliError` - the failure modes of `theme-ctl`.

use theme_manager_client::ClientError;
use thiserror::Error;

/// Errors `theme-ctl` reports: daemon-call failures pass through as
/// [`ClientError`], local output problems get their own variants.
#[derive(Debug, Error)]
pub enum CliError {
    /// The daemon call failed - transport, subscription or
    /// GraphQL-level errors stay distinguishable.
    #[error(transparent)]
    Client(#[from] ClientError),
    /// A `--json` result failed to serialize - unreachable for the
    /// model types, kept for honesty.
    #[error("failed to encode output as JSON: {0}")]
    JsonEncode(#[from] serde_json::Error),
}
