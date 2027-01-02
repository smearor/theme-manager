//! `reload()` method of [`ThemeManagerClient`].

use crate::Applied;
use crate::ClientError;
use crate::ThemeManagerClient;
use crate::mutations::reload::query::ReloadMutation;
use crate::wire::AppliedWire;

impl ThemeManagerClient {
    /// Reloads `config.toml` and `themes.toml` - confirmed on
    /// `ConfigReloaded` (`reload` mutation).
    pub async fn reload(&self) -> Result<Applied, ClientError> {
        let wire: AppliedWire = self.call_mutation::<ReloadMutation, _, _>("reload", ()).await?;
        wire.try_into()
    }
}
