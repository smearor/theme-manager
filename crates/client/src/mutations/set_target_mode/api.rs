//! `set_target_mode()` method of [`ThemeManagerClient`].

use theme_manager_model::Label;
use theme_manager_model::StyleMode;

use crate::Applied;
use crate::ClientError;
use crate::ThemeManagerClient;
use crate::mutations::set_target_mode::query::SetTargetModeArgs;
use crate::mutations::set_target_mode::query::SetTargetModeMutation;
use crate::wire::AppliedWire;

impl ThemeManagerClient {
    /// Sets target `target`'s participation `mode` - confirmed on
    /// the matching `TargetModeChanged` (`setTargetMode` mutation).
    pub async fn set_target_mode(&self, target: Label, mode: StyleMode) -> Result<Applied, ClientError> {
        let wire: AppliedWire = self
            .call_mutation::<SetTargetModeMutation, _, _>("setTargetMode", SetTargetModeArgs { target, mode: mode.into() })
            .await?;
        wire.try_into()
    }
}
