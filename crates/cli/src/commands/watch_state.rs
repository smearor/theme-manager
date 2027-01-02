//! `watch-state` - the `stateChanged` subscription's runner.

use crate::error::CliError;
use crate::out;
use futures_util::StreamExt;
use futures_util::pin_mut;
use theme_manager_client::ThemeManagerClient;

/// Prints the state projection after every change - until the stream
/// ends or Ctrl+C stops it.
pub(crate) async fn run(client: &ThemeManagerClient, json: bool) -> Result<(), CliError> {
    let states = client.state_changes().await?;
    pin_mut!(states);
    loop {
        tokio::select! {
            item = states.next() => match item {
                Some(Ok(snapshot)) if json => out::json(&snapshot)?,
                Some(Ok(snapshot)) => {
                    out::snapshot(&snapshot);
                    println!("---");
                }
                Some(Err(error)) => return Err(error.into()),
                None => break,
            },
            _ = tokio::signal::ctrl_c() => break,
        }
    }
    Ok(())
}
