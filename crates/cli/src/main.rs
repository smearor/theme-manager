//! `theme-ctl` - the remote control CLI for `theme-managerd`.
//!
//! Every subcommand maps to one field of the daemon's GraphQL
//! schema: `list`/`current`/`snapshot` to the queries, `set`/
//! `preview`/`mode`/`follow`/`reload` to the mutations and `watch`
//! to the `themeEvents` subscription. The endpoint defaults to
//! `http://127.0.0.1:7280/graphql`; `--endpoint` or
//! `THEME_MANAGER_ENDPOINT` overrides it, `--token` or
//! `THEME_MANAGER_TOKEN` the Bearer token (else `client.toml` /
//! `$XDG_RUNTIME_DIR/theme-manager/auth.token` resolve it).
//! `shell-completions` is local - it generates from the clap tree
//! without a daemon connection.

mod args;
mod commands;
mod completions;
mod error;
mod out;

use crate::args::Args;
use crate::args::Commands;
use clap::Parser;
use miette::IntoDiagnostic;
use theme_manager_client::Endpoint;
use theme_manager_client::ThemeManagerClient;
use tokio::runtime::Builder;

fn main() -> miette::Result<()> {
    let args = Args::parse();
    // A local command: generating completions needs neither the async
    // runtime nor a daemon connection.
    if let Commands::ShellCompletions(action) = &args.command {
        return completions::run(action).into_diagnostic();
    }
    Builder::new_current_thread()
        .enable_all()
        .build()
        .into_diagnostic()?
        .block_on(async {
            let client = match &args.token {
                Some(token) => ThemeManagerClient::with_token(Endpoint::new(args.endpoint.clone()), token.clone()),
                None => ThemeManagerClient::new(Endpoint::new(args.endpoint.clone())),
            }?;
            commands::run(&client, &args.command, args.json).await
        })
        .into_diagnostic()?;
    Ok(())
}
