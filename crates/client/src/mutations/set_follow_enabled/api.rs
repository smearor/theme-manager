//! `set_follow_enabled()` method of [`ThemeManagerClient`].

use crate::Applied;
use crate::ClientError;
use crate::ThemeManagerClient;
use crate::mutations::set_follow_enabled::query::SetFollowEnabledArgs;
use crate::mutations::set_follow_enabled::query::SetFollowEnabledMutation;
use crate::wire::AppliedWire;

impl ThemeManagerClient {
    /// Switches the follow pipeline globally - confirmed on
    /// `FollowToggled` (`setFollowEnabled` mutation).
    pub async fn set_follow_enabled(&self, enabled: bool) -> Result<Applied, ClientError> {
        let wire: AppliedWire = self
            .call_mutation::<SetFollowEnabledMutation, _, _>("setFollowEnabled", SetFollowEnabledArgs { enabled })
            .await?;
        wire.try_into()
    }
}
