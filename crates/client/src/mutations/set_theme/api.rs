//! `set_theme()` method of [`ThemeManagerClient`].

use theme_manager_model::ThemeName;

use crate::Applied;
use crate::ClientError;
use crate::ThemeManagerClient;
use crate::mutations::set_theme::query::SetThemeMutation;
use crate::queries::theme::query::ThemeArgs;
use crate::wire::AppliedWire;

impl ThemeManagerClient {
    /// Applies theme `name` - resolves once `ThemeApplied` reports
    /// the full provider rollout (`setTheme` mutation).
    pub async fn set_theme(&self, name: ThemeName) -> Result<Applied, ClientError> {
        let wire: AppliedWire = self.call_mutation::<SetThemeMutation, _, _>("setTheme", ThemeArgs { name }).await?;
        wire.try_into()
    }
}
