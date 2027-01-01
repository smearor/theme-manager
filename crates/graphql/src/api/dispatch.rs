use theme_manager_model::DomainEvent;
use theme_manager_model::ThemeCommand;
use theme_manager_runtime::ThemeManagerHandle;

use super::Applied;
use crate::GraphqlError;

/// Sends `command` through the runtime's confirmed-dispatch channel
/// and projects the outcome into [`Applied`]: the first `DomainEvent`
/// accepted by `matches` plus the post-application snapshot.
/// Rejections and channel failures become [`GraphqlError`]s.
pub async fn dispatch(handle: &ThemeManagerHandle, command: ThemeCommand, matches: impl Fn(&DomainEvent) -> bool) -> Result<Applied, GraphqlError> {
    handle.send_confirmed(command, matches).await.map(Applied::from).map_err(GraphqlError::from)
}
