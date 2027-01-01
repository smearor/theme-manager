//! `SvDict` - the `a{sv}` D-Bus dict projections of
//! `ThemeInfo`/`ApplyPlan`/`ApplyReport`: `String` keys to
//! `Variant` values, with the `Type`/`Serialize` passthrough zbus'
//! `#[interface]` signature derivation needs.

use crate::ApplyPlan;
use crate::ApplyReport;
use crate::ThemeInfo;
use std::collections::HashMap;
use std::ops::Deref;
use std::ops::DerefMut;
use zbus::Signature;
use zbus::Type;
use zbus::Variant;

/// `theme`/`mode`/`detail` → string variant.
fn str_value(value: impl Into<String>) -> Variant<'static> {
    Variant::new(value.into())
}

/// `as` (array of strings).
fn str_array(items: impl IntoIterator<Item = String>) -> Variant<'static> {
    Variant::new(items.into_iter().collect::<Vec<_>>())
}

/// An `a{sv}` dict: `String` keys to `Variant` values. The owned
/// values keep the signature lifetime-free; the `Type` impl delegates
/// to the wrapped map's so the wire signature stays `a{sv}` (not the
/// `(a{sv})` structure a derived impl would claim).
#[derive(Debug, Default, Clone, serde::Serialize)]
#[serde(transparent)]
pub struct SvDict(HashMap<String, Variant<'static>>);

impl SvDict {
    /// `key → Variant::new(value)` - the general insert for arrays,
    /// nested dicts and scalars.
    fn insert_variant(&mut self, key: &str, value: impl Into<Variant<'static>>) {
        self.0.insert(key.into(), value.into());
    }

    /// `key → s` - the string-vocabulary insert (Display forms, JSON).
    fn insert_str(&mut self, key: &str, value: impl Into<String>) {
        self.0.insert(key.into(), str_value(value));
    }

    /// `key → as` - a string list (`providers`, theme names).
    fn insert_str_array(&mut self, key: &str, items: impl IntoIterator<Item = String>) {
        self.0.insert(key.into(), str_array(items));
    }
}

impl Type for SvDict {
    const SIGNATURE: &'static Signature = <HashMap<String, Variant<'static>>>::SIGNATURE;
}

/// The dict crosses as a `v` variant holding `a{sv}` - nested dict
/// arrays (`steps`, `reports`) chain over `Vec<SvDict>`'s
/// `Into<Variant>` which needs this impl.
impl From<SvDict> for Variant<'static> {
    fn from(dict: SvDict) -> Self {
        Variant::Dict(dict.0.into())
    }
}

impl Deref for SvDict {
    type Target = HashMap<String, Variant<'static>>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for SvDict {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

/// One `ThemeInfo` as `a{sv}` - the rows of `ListThemes` and the
/// return of `DescribeTheme`. `preview_image_path` is a `PathBuf`, so
/// it crosses as its display string; absent optionals are `''`.
impl From<&ThemeInfo> for SvDict {
    fn from(info: &ThemeInfo) -> Self {
        let mut dict = SvDict::default();
        dict.insert_str("name", info.name.to_string());
        dict.insert_str("description", info.description.clone());
        dict.insert_str("mode", info.mode.to_string());
        dict.insert_str("preview_icon", info.preview_icon.clone().unwrap_or_default());
        dict.insert_str(
            "preview_image_path",
            info.preview_image_path.as_ref().map(|path| path.display().to_string()).unwrap_or_default(),
        );
        dict.insert_str_array("providers", info.providers.iter().map(|provider| provider.to_string()));
        dict.insert_variant("follow_enabled", Variant::new(info.follow_enabled));
        dict
    }
}

/// One `ApplyPlan` as `a{sv}` - the `PreviewTheme` return: `theme`,
/// `effective_mode` and `steps` (`aa{sv}` with `provider` +
/// `payload` as its JSON serde shape - the resolved fragment dicts
/// have no D-Bus codec of their own).
impl From<&ApplyPlan> for SvDict {
    fn from(plan: &ApplyPlan) -> Self {
        let mut dict = SvDict::default();
        dict.insert_str("theme", plan.theme.to_string());
        dict.insert_str("effective_mode", plan.effective_mode.to_string());
        let steps: Vec<SvDict> = plan
            .steps
            .iter()
            .map(|step| {
                let mut dict = SvDict::default();
                dict.insert_str("provider", step.provider.to_string());
                dict.insert_str("payload", serde_json::to_string(&step.payload).unwrap_or_else(|_| "null".to_string()));
                dict
            })
            .collect();
        dict.insert_variant("steps", Variant::new(&steps));
        dict
    }
}

/// One `ApplyReport` as `a{sv}` - the second `ThemeApplied` signal
/// payload: `theme` plus `reports` (`aa{sv}` of
/// `provider`/`status`/`detail`).
impl From<&ApplyReport> for SvDict {
    fn from(report: &ApplyReport) -> Self {
        let mut dict = SvDict::default();
        dict.insert_str("theme", report.theme.to_string());
        let reports: Vec<SvDict> = report
            .reports
            .iter()
            .map(|provider_report| {
                let mut dict = SvDict::default();
                dict.insert_str("provider", provider_report.provider.to_string());
                dict.insert_str("status", provider_report.status.to_string());
                dict.insert_str("detail", provider_report.detail.clone());
                dict
            })
            .collect();
        dict.insert_variant("reports", Variant::new(&reports));
        dict
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ProviderName;
    use crate::ThemeMode;
    use crate::ThemeName;

    /// The `ThemeInfo` dict carries the §9 key set with enums as
    /// `Display` strings and providers as `as`.
    #[test]
    fn theme_info_dict_keys_and_enum_strings() {
        let info = ThemeInfo {
            name: ThemeName::new("Halloween").expect("name"),
            description: "dark".to_string(),
            mode: ThemeMode::Dark,
            preview_icon: None,
            preview_image_path: None,
            providers: vec![ProviderName::Style, ProviderName::Portal],
            follow_enabled: true,
        };
        let dict = SvDict::from(&info);
        for key in [
            "name",
            "description",
            "mode",
            "preview_icon",
            "preview_image_path",
            "providers",
            "follow_enabled",
        ] {
            assert!(dict.contains_key(key), "missing key {key}");
        }
        let mode = String::try_from(dict["mode"].clone()).expect("mode is a string");
        assert_eq!(mode, "dark");
        let providers = Vec::<String>::try_from(dict["providers"].clone()).expect("providers is as");
        assert_eq!(providers, vec!["style".to_string(), "portal".to_string()]);
    }
}
