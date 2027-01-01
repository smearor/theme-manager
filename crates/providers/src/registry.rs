use futures_util::future::join_all;
use std::collections::BTreeMap;
use std::time::Instant;
use theme_manager_model::ApplyContext;
use theme_manager_model::ApplyPlan;
use theme_manager_model::ApplyReport;
use theme_manager_model::PlannedApply;
use theme_manager_model::ProviderName;
use theme_manager_model::ProviderReport;
use theme_manager_model::ProviderStatus;
use theme_manager_model::ThemeProvider;
use tokio::time::timeout;
use tracing::warn;

/// The provider dispatch table - `ProviderName` → `ThemeProvider`.
///
/// `apply_all` executes the plan's steps in parallel; a step whose
/// channel is unregistered, unreachable or fails degrades to a
/// report entry, never an error - graceful degradation from day 1
/// (§3, §17.1.3).
#[derive(Default)]
pub struct ProviderRegistry {
    /// `ProviderName`-keyed implementations.
    providers: BTreeMap<ProviderName, Box<dyn ThemeProvider>>,
}

impl ProviderRegistry {
    /// An empty registry - every step reports `Unavailable`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers `provider` under its declared channel name (last
    /// registration wins).
    pub fn register(&mut self, provider: impl ThemeProvider + 'static) {
        self.providers.insert(provider.name(), Box::new(provider));
    }

    /// The production channel set: the real `Style` provider against
    /// the default process-manager endpoint plus the `Hyprland`,
    /// `Wallpaper` and `Portal` stubs.
    ///
    /// A style client that fails to build is not fatal - the channel
    /// reports `Unavailable` like any unreachable one.
    pub fn production() -> Self {
        let mut registry = Self::new();
        match crate::StyleProvider::new_default() {
            Ok(provider) => registry.register(provider),
            Err(error) => warn!(%error, "style provider not registered"),
        }
        registry.register(crate::HyprlandProvider);
        registry.register(crate::WallpaperProvider);
        registry.register(crate::PortalProvider);
        registry
    }

    /// Executes every plan step concurrently (`join_all` keeps the
    /// reports in plan order) and aggregates them into the
    /// [`ApplyReport`].
    pub async fn apply_all(&self, plan: &ApplyPlan, context: &ApplyContext) -> ApplyReport {
        let futures = plan.steps.iter().map(|step| self.execute_step(step, context));
        ApplyReport {
            theme: plan.theme.clone(),
            reports: join_all(futures).await,
            applied_at: Instant::now(),
        }
    }

    /// One step: registration → reachability → the timed apply call.
    /// Every condition the provider does not answer becomes a report
    /// entry instead of an error.
    async fn execute_step(&self, step: &PlannedApply, context: &ApplyContext) -> ProviderReport {
        let Some(provider) = self.providers.get(&step.provider) else {
            return self.report(step, ProviderStatus::Unavailable, format!("no provider registered for '{}'", step.provider.as_str()));
        };
        if !provider.available().await {
            return self.report(step, ProviderStatus::Unavailable, format!("provider '{}' is not reachable", step.provider.as_str()));
        }
        match timeout(context.provider_timeout, provider.apply(step, context)).await {
            Ok(report) => report,
            Err(_elapsed) => self.report(
                step,
                ProviderStatus::Failed,
                format!("provider '{}' timed out after {:?}", step.provider.as_str(), context.provider_timeout),
            ),
        }
    }

    /// A report the registry itself produces (unregistered,
    /// unreachable, timed out) - `provider` is always the step's
    /// channel, never the executing implementation.
    fn report(&self, step: &PlannedApply, status: ProviderStatus, detail: String) -> ProviderReport {
        ProviderReport {
            provider: step.provider,
            status,
            detail,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ProviderRegistry;
    use std::future::Future;
    use std::pin::Pin;
    use std::time::Duration;
    use theme_manager_model::ApplyContext;
    use theme_manager_model::ApplyPlan;
    use theme_manager_model::EffectiveMode;
    use theme_manager_model::PlannedApply;
    use theme_manager_model::ProviderName;
    use theme_manager_model::ProviderReport;
    use theme_manager_model::ProviderStatus;
    use theme_manager_model::ResolvedFragment;
    use theme_manager_model::StyleSet;
    use theme_manager_model::ThemeName;
    use theme_manager_model::ThemeProvider;

    /// A scripted provider for the registry tests.
    enum FakeBehavior {
        /// `available` true, apply reports `Applied`.
        Applied,
        /// `available` false - the apply must never run.
        Unavailable,
        /// `available` true, apply reports `Failed`.
        Failed,
        /// `available` true, apply sleeps past the context timeout.
        Hang,
    }

    /// [`ThemeProvider`] driven by [`FakeBehavior`].
    struct FakeProvider {
        /// The channel the fake answers to.
        name: ProviderName,
        /// The scripted outcome.
        behavior: FakeBehavior,
    }

    impl ThemeProvider for FakeProvider {
        fn name(&self) -> ProviderName {
            self.name
        }

        fn available<'a>(&'a self) -> Pin<Box<dyn Future<Output = bool> + Send + 'a>> {
            Box::pin(async move { !matches!(self.behavior, FakeBehavior::Unavailable) })
        }

        fn apply<'a>(&'a self, step: &'a PlannedApply, _context: &'a ApplyContext) -> Pin<Box<dyn Future<Output = ProviderReport> + Send + 'a>> {
            Box::pin(async move {
                let report = |status, detail: &str| ProviderReport {
                    provider: step.provider,
                    status,
                    detail: detail.to_string(),
                };
                match self.behavior {
                    FakeBehavior::Applied => report(ProviderStatus::Applied, "applied"),
                    FakeBehavior::Unavailable => panic!("apply must not run when available() is false"),
                    FakeBehavior::Failed => report(ProviderStatus::Failed, "boom"),
                    FakeBehavior::Hang => {
                        tokio::time::sleep(Duration::from_secs(60)).await;
                        report(ProviderStatus::Applied, "slept through the timeout")
                    }
                }
            })
        }
    }

    fn plan(providers: &[ProviderName]) -> ApplyPlan {
        ApplyPlan {
            theme: ThemeName::new("Halloween").expect("name"),
            effective_mode: EffectiveMode::Dark,
            steps: providers
                .iter()
                .map(|provider| PlannedApply {
                    provider: *provider,
                    payload: ResolvedFragment::Style(StyleSet::default()),
                })
                .collect(),
        }
    }

    fn context(timeout: Duration) -> ApplyContext {
        ApplyContext {
            effective_mode: EffectiveMode::Dark,
            targets: Vec::new(),
            provider_timeout: timeout,
        }
    }

    #[tokio::test]
    async fn unregistered_provider_reports_unavailable() {
        let registry = ProviderRegistry::new();
        let report = registry.apply_all(&plan(&[ProviderName::Style]), &context(Duration::from_secs(1))).await;
        assert!(matches!(
            report.reports.as_slice(),
            [ProviderReport {
                provider: ProviderName::Style,
                status: ProviderStatus::Unavailable,
                ..
            }]
        ));
    }

    #[tokio::test]
    async fn reachable_fake_reports_applied() {
        let mut registry = ProviderRegistry::new();
        registry.register(FakeProvider {
            name: ProviderName::Style,
            behavior: FakeBehavior::Applied,
        });
        let report = registry.apply_all(&plan(&[ProviderName::Style]), &context(Duration::from_secs(1))).await;
        assert!(matches!(
            report.reports.as_slice(),
            [ProviderReport {
                status: ProviderStatus::Applied,
                ..
            }]
        ));
    }

    #[tokio::test]
    async fn unavailable_fake_skips_apply() {
        let mut registry = ProviderRegistry::new();
        registry.register(FakeProvider {
            name: ProviderName::Style,
            behavior: FakeBehavior::Unavailable,
        });
        let report = registry.apply_all(&plan(&[ProviderName::Style]), &context(Duration::from_secs(1))).await;
        assert!(matches!(
            report.reports.as_slice(),
            [ProviderReport {
                status: ProviderStatus::Unavailable,
                ..
            }]
        ));
    }

    #[tokio::test]
    async fn hanging_apply_times_out_as_failed() {
        let mut registry = ProviderRegistry::new();
        registry.register(FakeProvider {
            name: ProviderName::Style,
            behavior: FakeBehavior::Hang,
        });
        let report = registry.apply_all(&plan(&[ProviderName::Style]), &context(Duration::from_millis(20))).await;
        assert!(matches!(
            report.reports.as_slice(),
            [ProviderReport {
                status: ProviderStatus::Failed,
                ..
            }]
        ));
    }

    #[tokio::test]
    async fn mixed_steps_keep_plan_order() {
        let mut registry = ProviderRegistry::new();
        registry.register(FakeProvider {
            name: ProviderName::Hyprland,
            behavior: FakeBehavior::Applied,
        });
        registry.register(FakeProvider {
            name: ProviderName::Style,
            behavior: FakeBehavior::Failed,
        });
        // Plan order is wire-key alphabetical: hyprland, style, wallpaper.
        let plan = plan(&[ProviderName::Hyprland, ProviderName::Style, ProviderName::Wallpaper]);
        let report = registry.apply_all(&plan, &context(Duration::from_secs(1))).await;
        let statuses: Vec<_> = report.reports.iter().map(|report| report.status).collect();
        assert_eq!(statuses, vec![ProviderStatus::Applied, ProviderStatus::Failed, ProviderStatus::Unavailable]);
    }
}
