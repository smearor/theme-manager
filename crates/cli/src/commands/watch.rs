//! `watch` - the `themeEvents` subscription's runner.

use crate::error::CliError;
use crate::out;
use futures_util::StreamExt;
use futures_util::pin_mut;
use theme_manager_client::ThemeEventsFilter;
use theme_manager_client::ThemeManagerClient;

/// Streams the engine's domain events - one `KIND summary` line each
/// (or a JSON line with `--json`) - until the stream ends or Ctrl+C
/// stops it.
pub(crate) async fn run(client: &ThemeManagerClient, json: bool) -> Result<(), CliError> {
    let events = client.subscribe_events(&ThemeEventsFilter::all()).await?;
    pin_mut!(events);
    loop {
        tokio::select! {
            item = events.next() => match item {
                Some(Ok(event)) if json => out::json(&event)?,
                Some(Ok(event)) => out::event(&event),
                Some(Err(error)) => return Err(error.into()),
                None => break,
            },
            _ = tokio::signal::ctrl_c() => break,
        }
    }
    Ok(())
}
