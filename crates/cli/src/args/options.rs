//! `Args` - the top-level clap parser of `theme-ctl`.

use crate::args::Commands;
use clap::Parser;
use theme_manager_client::Endpoint;

/// Command line arguments for `theme-ctl`.
#[derive(Debug, Parser)]
#[command(name = "theme-ctl", about = "Remote control for the theme-manager daemon", version)]
pub struct Args {
    /// The daemon's GraphQL endpoint URL - queries and mutations POST
    /// to it, subscriptions derive the `ws://` URL from it.
    #[arg(long, env = "THEME_MANAGER_ENDPOINT", default_value = Endpoint::DEFAULT, value_name = "URL")]
    pub endpoint: String,
    /// The Bearer token - normally unnecessary: `client.toml` and the
    /// daemon's `$XDG_RUNTIME_DIR/theme-manager/auth.token` resolve it
    /// automatically. Useful against a daemon on another host.
    #[arg(long, env = "THEME_MANAGER_TOKEN", value_name = "TOKEN")]
    pub token: Option<String>,
    /// Print results as JSON instead of tables/text.
    #[arg(long, global = true)]
    pub json: bool,
    /// The operation to run.
    #[command(subcommand)]
    pub command: Commands,
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    /// The derived command tree is internally consistent - arg
    /// conflicts, parsers and subcommand wiring assert at build time.
    #[test]
    fn clap_definition_is_valid() {
        Args::command().debug_assert();
    }
}
