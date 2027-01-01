//! The providers-side boundary layer: label conversion into
//! `process-manager-model` and the per-target `StylePush` assembly.
//! Everything that can live on the model types does - `EffectiveMode`
//! → `ColorScheme` is `From<EffectiveMode>`, the §4.2
//! merge is `StyleSet::named_colors_for`, the stylesheet read is
//! `StylesheetSource::resolve`. What remains here is what cannot
//! move: `pm_label` crosses a crate boundary the model deliberately
//! does not know (see its rustdoc).

use process_manager_client::model::Label as PmLabel;
use theme_manager_model::ApplyContext;
use theme_manager_model::Label;
use theme_manager_model::NamedColors;
use theme_manager_model::StyleMode;
use theme_manager_model::StyleSet;
use theme_manager_model::ThemeTarget;

/// One target's push set, resolved from the `StyleSet` fragment and
/// the apply context - everything the provider needs per
/// `processes(label)` mutation batch.
pub(crate) struct StylePush {
    /// The theme-manager label - carried for failure detail.
    pub(crate) label: Label,
    /// The label in `process-manager-model` form (selector input).
    pub(crate) pm_label: PmLabel,
    /// The mode the manager declares to the app (`set_style_mode`) -
    /// already the contract type (`StyleMode` is a re-export).
    pub(crate) style_mode: StyleMode,
    /// `false` for `StyleMode::None` targets - they receive the mode
    /// declaration only, never styling writes.
    pub(crate) styled: bool,
    /// `set_named_colors` payload: theme colors + merged
    /// `theme_color_1..5` palette + the target's overrides on top.
    pub(crate) named_colors: NamedColors,
}

impl StylePush {
    /// The push set for one target - the resolved mode comes from the
    /// context's `ThemeTarget` (the engine resolves reported wins
    /// over configured).
    fn new(set: &StyleSet, target: &ThemeTarget) -> Self {
        Self {
            label: target.label.clone(),
            pm_label: pm_label(&target.label),
            style_mode: target.mode,
            styled: target.mode != StyleMode::None,
            named_colors: set.named_colors_for(target),
        }
    }
}

/// One [`StylePush`] per configured target.
pub(crate) fn pushes(set: &StyleSet, context: &ApplyContext) -> Vec<StylePush> {
    context.targets.iter().map(|target| StylePush::new(set, target)).collect()
}

/// Label conversion - `theme-manager-model`'s validated newtype into
/// `process-manager-model`'s (infallible there; the non-empty
/// invariant carries over). A `From` impl cannot express this: the
/// orphan rule blocks both directions (each `From` would put a
/// foreign trait over a foreign `Self`), and `theme-manager-model`
/// deliberately does not depend on `process-manager-model` (Phase
/// 1.2 boundary decision) - the conversion lives here, at the edge.
fn pm_label(label: &Label) -> PmLabel {
    PmLabel::new(label.as_str())
}

#[cfg(test)]
mod tests {
    use super::pushes;
    use std::time::Duration;
    use theme_manager_model::ApplyContext;
    use theme_manager_model::EffectiveMode;
    use theme_manager_model::Label;
    use theme_manager_model::NamedColors;
    use theme_manager_model::StyleMode;
    use theme_manager_model::StyleSet;
    use theme_manager_model::ThemeTarget;

    fn target(label: &str, mode: StyleMode) -> ThemeTarget {
        ThemeTarget {
            label: Label::new(label).expect("label"),
            mode,
            overrides: NamedColors::default(),
        }
    }

    #[test]
    fn pushes_declare_mode_for_every_target() {
        let set = StyleSet::default();
        let context = ApplyContext {
            effective_mode: EffectiveMode::Dark,
            targets: vec![target("styled-app", StyleMode::Fixed), target("unmanaged-app", StyleMode::None)],
            provider_timeout: Duration::from_secs(1),
        };
        let pushes = pushes(&set, &context);
        assert_eq!(pushes.len(), 2);
        assert!(pushes[0].styled);
        assert_eq!(pushes[0].style_mode, StyleMode::Fixed);
        assert_eq!(theme_manager_model::ColorScheme::from(context.effective_mode), theme_manager_model::ColorScheme::PreferDark);
        assert!(!pushes[1].styled);
        assert_eq!(pushes[1].style_mode, StyleMode::None);
    }
}
