use crate::style::wire;
use crate::style::wire::StylePush;
use process_manager_client::ClientError;
use process_manager_client::ProcessManagerClient;
use process_manager_client::ProcessSelector;
use std::future::Future;
use std::pin::Pin;
use theme_manager_model::ApplyContext;
use theme_manager_model::ColorScheme;
use theme_manager_model::PlannedApply;
use theme_manager_model::ProviderName;
use theme_manager_model::ProviderReport;
use theme_manager_model::ProviderStatus;
use theme_manager_model::ResolvedFragment;
use theme_manager_model::StylesheetSource;
use theme_manager_model::ThemeProvider;

/// The `io.smearor.Style1` channel: pushes the resolved `StyleSet`
/// to every configured target through the process-manager's
/// `processes(label)` mutations (`set_style_mode` for every target;
/// `set_named_colors`, `set_color_scheme` and `set_stylesheet` for
/// participating ones).
///
/// The label-scoped mutation fans out to all processes under a
/// label server-side - one round-trip per property per target, no
/// `state` query needed.
pub struct StyleProvider {
    /// The GraphQL client - default endpoint + resolved token.
    client: ProcessManagerClient,
}

impl StyleProvider {
    /// A provider against the default `127.0.0.1:7080` endpoint; the
    /// auth token resolves as `ProcessManagerClient::new_default`
    /// describes.
    pub fn new_default() -> Result<Self, ClientError> {
        Ok(Self::new(ProcessManagerClient::new_default()?))
    }

    /// A provider over a pre-built client (custom endpoint/token).
    pub fn new(client: ProcessManagerClient) -> Self {
        Self { client }
    }

    /// One target's mutation batch: `style_mode` always (the
    /// manager's declaration), the styling writes only for
    /// participating modes. The first failed mutation ends the
    /// target's batch - the error lands in the step's detail.
    async fn push_target(&self, push: &StylePush, color_scheme: ColorScheme, stylesheet: Option<&str>) -> Result<(), ClientError> {
        let selector = ProcessSelector::label(&push.pm_label);
        if push.styled {
            self.client.set_named_colors(&selector, push.named_colors.clone()).await?;
            self.client.set_color_scheme(&selector, color_scheme).await?;
            if let Some(css) = stylesheet {
                self.client.set_stylesheet(&selector, css.to_string()).await?;
            }
        }
        self.client.set_style_mode(&selector, push.style_mode).await?;
        Ok(())
    }
}

impl ThemeProvider for StyleProvider {
    fn name(&self) -> ProviderName {
        ProviderName::Style
    }

    /// `allowedCommands` as the cheap reachability probe - a
    /// reachable daemon answers it, an unreachable one makes
    /// `available` false and the step skips.
    fn available<'a>(&'a self) -> Pin<Box<dyn Future<Output = bool> + Send + 'a>> {
        Box::pin(async move { self.client.allowed_commands().await.is_ok() })
    }

    /// Pushes the resolved set to all targets; per-target failures
    /// aggregate into the report's detail (one bad target never
    /// aborts the rest - §3 graceful degradation).
    fn apply<'a>(&'a self, step: &'a PlannedApply, context: &'a ApplyContext) -> Pin<Box<dyn Future<Output = ProviderReport> + Send + 'a>> {
        Box::pin(async move {
            let report = |status, detail: String| ProviderReport {
                provider: ProviderName::Style,
                status,
                detail,
            };
            let ResolvedFragment::Style(set) = &step.payload else {
                return report(ProviderStatus::Failed, "payload is not a style fragment".to_string());
            };
            let mut failures = Vec::new();
            let stylesheet = match set.stylesheet.as_ref().map(StylesheetSource::resolve).transpose() {
                Ok(stylesheet) => stylesheet,
                Err(error) => {
                    failures.push(format!("stylesheet: {error}"));
                    None
                }
            };
            let pushes = wire::pushes(set, context);
            for push in &pushes {
                if let Err(error) = self.push_target(push, context.effective_mode.into(), stylesheet.as_deref()).await {
                    failures.push(format!("{}: {error}", push.label));
                }
            }
            if failures.is_empty() {
                report(ProviderStatus::Applied, format!("{} target(s) styled", pushes.len()))
            } else {
                report(
                    ProviderStatus::Failed,
                    format!("{}/{} target(s) styled - {}", pushes.len() - failures.len(), pushes.len(), failures.join("; ")),
                )
            }
        })
    }
}
