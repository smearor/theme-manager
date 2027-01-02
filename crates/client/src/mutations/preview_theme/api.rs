//! `preview_theme()` method of [`ThemeManagerClient`].

use theme_manager_model::ApplyPlan;
use theme_manager_model::ThemeName;

use crate::ClientError;
use crate::ThemeManagerClient;
use crate::mutations::preview_theme::query::PreviewThemeMutation;
use crate::queries::theme::query::ThemeArgs;
use crate::wire::ApplyPlanWire;

impl ThemeManagerClient {
    /// Computes theme `name`'s `ApplyPlan` without applying it -
    /// the resolved fragments and provider steps a `set_theme` would
    /// run (`previewTheme` mutation).
    pub async fn preview_theme(&self, name: ThemeName) -> Result<ApplyPlan, ClientError> {
        let wire: ApplyPlanWire = self.call_mutation::<PreviewThemeMutation, _, _>("previewTheme", ThemeArgs { name }).await?;
        Ok(wire.into())
    }
}
