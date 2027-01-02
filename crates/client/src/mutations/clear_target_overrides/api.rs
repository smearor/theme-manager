//! `clear_target_overrides()` method of [`ThemeManagerClient`].

use theme_manager_model::Label;

use crate::Applied;
use crate::ClientError;
use crate::ThemeManagerClient;
use crate::mutations::clear_target_overrides::query::ClearTargetOverridesArgs;
use crate::mutations::clear_target_overrides::query::ClearTargetOverridesMutation;
use crate::wire::AppliedWire;

impl ThemeManagerClient {
    /// Clears target `target`'s permanent named-color overrides -
    /// emits no event; the returned snapshot carries the cleared
    /// overrides (`clearTargetOverrides` mutation).
    pub async fn clear_target_overrides(&self, target: Label) -> Result<Applied, ClientError> {
        let wire: AppliedWire = self
            .call_mutation::<ClearTargetOverridesMutation, _, _>("clearTargetOverrides", ClearTargetOverridesArgs { target })
            .await?;
        wire.try_into()
    }
}
