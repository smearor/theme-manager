//! Wire shapes on the D-Bus side: `NamedColors` and the target
//! table as `a{ss}` maps, theme names as `as` - string vocabularies,
//! never enum indices. The `a{sv}` dict projections live in
//! [`crate::sv_dict`].

use std::collections::HashMap;
use theme_manager_model::NamedColors;
use theme_manager_model::TargetStatus;
/// `a{ss}` of a named-color set: `name → #rrggbb` - the payload of
/// `FollowDerived`.
pub(crate) fn named_colors_map(colors: &NamedColors) -> HashMap<String, String> {
    colors.as_map().iter().map(|(name, value)| (name.to_string(), value.clone())).collect()
}

/// `a{ss}` of the target table: `label → effective mode` - the
/// `Targets` property.
pub(crate) fn targets_map(targets: &[TargetStatus]) -> HashMap<String, String> {
    targets
        .iter()
        .map(|status| (status.label.to_string(), status.effective_mode.to_string()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use theme_manager_model::Label;
    use theme_manager_model::StyleMode;

    /// `a{ss}` carries the color wire form `name → #rrggbb`.
    #[test]
    fn named_colors_map_pairs_hex_strings() {
        let colors = NamedColors::from(BTreeMap::from([("accent_color".to_string(), "#ff6b00".to_string())]));
        let map = named_colors_map(&colors);
        assert_eq!(map, HashMap::from([("accent_color".to_string(), "#ff6b00".to_string())]));
    }

    /// `a{ss}` of the target table maps label → `Display` mode.
    #[test]
    fn targets_map_uses_display_modes() {
        let targets = [TargetStatus {
            label: Label::new("sidebar").expect("label"),
            configured_mode: Some(StyleMode::Follow),
            reported_mode: None,
            effective_mode: StyleMode::Follow,
            last_manual_write: None,
        }];
        let map = targets_map(&targets);
        assert_eq!(map, HashMap::from([("sidebar".to_string(), "follow".to_string())]));
    }
}
