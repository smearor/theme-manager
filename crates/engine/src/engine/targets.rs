use crate::EngineError;
use smearor_commons_contract::DBusProperty;
use smearor_commons_contract::DBusPropertyName;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use theme_manager_model::DomainEvent;
use theme_manager_model::Label;
use theme_manager_model::NamedColors;
use theme_manager_model::StyleMode;
use theme_manager_model::StyleProperty;
use theme_manager_model::TargetStatus;
use theme_manager_model::ThemeTarget;

/// The target table: configured `[[targets]]` plus everything apps
/// self-reported (`StyleMode` writes, manual `Style1` properties).
///
/// Configured targets can appear after their apps already reported -
/// all three maps are independent overlays keyed by label.
pub(crate) struct Targets {
    /// Configured/command-set `StyleMode` per label.
    configured: BTreeMap<Label, ThemeTarget>,
    /// Modes apps self-reported (`StyleMode` property writes).
    reported: BTreeMap<Label, StyleMode>,
    /// Property name of the last manual `Style1` write per label.
    manual_writes: BTreeMap<Label, DBusPropertyName<'static>>,
}

impl Targets {
    /// A table pre-seeded with the configured `[[targets]]`.
    pub(crate) fn new(configured: BTreeMap<Label, ThemeTarget>) -> Self {
        Self {
            configured,
            reported: BTreeMap::new(),
            manual_writes: BTreeMap::new(),
        }
    }

    /// The resolved `StyleMode` of a label: self-report wins over the
    /// configured/command-set mode; unconfigured defaults to `fixed`
    /// (§6 - a reported `none` is never overridden).
    pub(crate) fn effective_mode(&self, label: &Label) -> StyleMode {
        self.reported
            .get(label)
            .copied()
            .or_else(|| self.configured.get(label).map(|target| target.mode))
            .unwrap_or_default()
    }

    /// `SetTargetMode` - updates the mode; unknown labels create a
    /// target entry (targets can appear before their config).
    pub(crate) fn set_mode(&mut self, target: &Label, mode: StyleMode) -> DomainEvent {
        self.configured
            .entry(target.clone())
            .or_insert_with(|| ThemeTarget {
                label: target.clone(),
                mode: StyleMode::Fixed,
                overrides: NamedColors::default(),
            })
            .mode = mode;
        DomainEvent::TargetModeChanged { target: target.clone(), mode }
    }

    /// `ClearTargetOverrides` - empties a target's override map; an
    /// unknown label is an error.
    pub(crate) fn clear_overrides(&mut self, target: &Label) -> Result<(), EngineError> {
        self.configured
            .get_mut(target)
            .ok_or_else(|| EngineError::UnknownTarget { label: target.clone() })?
            .overrides = NamedColors::default();
        Ok(())
    }

    /// `TargetStyleObserved` - records the write on the target's
    /// status (last writer wins, no rollback; remember-adoption of
    /// manual colors lands in Phase 8.2).
    pub(crate) fn observe_style(&mut self, label: &Label, property: &StyleProperty) -> DomainEvent {
        self.manual_writes.insert(label.clone(), property.dbus_name());
        DomainEvent::StyleOverrideObserved {
            label: label.clone(),
            property: property.clone(),
        }
    }

    /// The `ThemeSnapshot.targets` projection over the union of all
    /// three overlays.
    pub(crate) fn statuses(&self) -> Vec<TargetStatus> {
        let mut labels: BTreeSet<&Label> = BTreeSet::new();
        labels.extend(self.configured.keys());
        labels.extend(self.reported.keys());
        labels.extend(self.manual_writes.keys());
        labels
            .into_iter()
            .map(|label| TargetStatus {
                label: label.clone(),
                configured_mode: self.configured.get(label).map(|target| target.mode),
                reported_mode: self.reported.get(label).copied(),
                effective_mode: self.effective_mode(label),
                last_manual_write: self.manual_writes.get(label).copied().map(String::from),
            })
            .collect()
    }

    /// The `ApplyContext.targets` projection: the configured targets
    /// with their *effective* modes (self-reported wins over
    /// configured).
    pub(crate) fn apply_targets(&self) -> Vec<ThemeTarget> {
        self.configured
            .values()
            .cloned()
            .map(|mut target| {
                target.mode = self.effective_mode(&target.label);
                target
            })
            .collect()
    }

    /// The labels whose effective mode records themes
    /// (`remember`/`follow`; remember = follow ⊃ remember, §6).
    pub(crate) fn remembering_labels(&self) -> Vec<Label> {
        self.configured
            .keys()
            .filter(|label| matches!(self.effective_mode(label), StyleMode::Remember | StyleMode::Follow))
            .cloned()
            .collect()
    }

    /// `Reload` swaps the configured table; reported modes and manual
    /// writes survive (apps still hold them).
    pub(crate) fn replace_configured(&mut self, configured: BTreeMap<Label, ThemeTarget>) {
        self.configured = configured;
    }
}
