use crate::HyprlandFragment;
use crate::ModelError;
use crate::PortalFragment;
use crate::ProviderName;
use crate::StyleFragment;
use crate::Validation;
use crate::WallpaperFragment;
use serde::Deserialize;
use serde::Deserializer;
use serde::Serialize;
use serde::Serializer;
use serde::de::Error;
use serde::de::MapAccess;
use serde::de::Visitor;
use serde::ser::SerializeMap;
use std::fmt;

/// One provider channel of a theme - deserializes **keyed**: the
/// `ProviderName` key of the theme's `fragments` map selects the
/// variant (`style`/`hyprland`/`wallpaper`/`portal`). Standalone wire
/// form is a single-key map `{"hyprland": {...}}`; never untagged -
/// `dark`/`light` fragments would otherwise be ambiguous (§17.5.0).
#[derive(Debug, Clone, PartialEq)]
pub enum ThemeFragment {
    /// `io.smearor.Style1` rollout (named colors, palette, stylesheet).
    /// Boxed - the style set dwarfs the other variants.
    Style(Box<StyleFragment>),
    /// `hyprland-ctld` keyword batch.
    Hyprland(HyprlandFragment),
    /// `wallpaperd` object activation.
    Wallpaper(WallpaperFragment),
    /// xdg-desktop-portal `color-scheme` write.
    Portal(PortalFragment),
}

impl ThemeFragment {
    /// The provider key this fragment answers to.
    pub fn provider_name(&self) -> ProviderName {
        match self {
            ThemeFragment::Style(_) => ProviderName::style(),
            ThemeFragment::Hyprland(_) => ProviderName::hyprland(),
            ThemeFragment::Wallpaper(_) => ProviderName::wallpaper(),
            ThemeFragment::Portal(_) => ProviderName::portal(),
        }
    }
}

/// The enum is the dispatch point: every fragment payload validates
/// in its own shape (`DualMode` traversal for mode-sensitive ones,
/// structural checks for the invariant payloads).
impl Validation for ThemeFragment {
    type Context = str;

    fn validate(&self, owner: &str) -> Result<(), ModelError> {
        match self {
            ThemeFragment::Style(fragment) => fragment.validate(owner),
            ThemeFragment::Hyprland(fragment) => fragment.validate(owner),
            ThemeFragment::Wallpaper(fragment) => fragment.validate(owner),
            ThemeFragment::Portal(fragment) => fragment.validate(owner),
        }
    }
}

impl Serialize for ThemeFragment {
    /// Single-key map `{"style": {...}}`.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(1))?;
        match self {
            ThemeFragment::Style(fragment) => map.serialize_entry(ProviderName::STYLE, fragment)?,
            ThemeFragment::Hyprland(fragment) => map.serialize_entry(ProviderName::HYPRLAND, fragment)?,
            ThemeFragment::Wallpaper(fragment) => map.serialize_entry(ProviderName::WALLPAPER, fragment)?,
            ThemeFragment::Portal(fragment) => map.serialize_entry(ProviderName::PORTAL, fragment)?,
        }
        map.end()
    }
}

impl<'de> Deserialize<'de> for ThemeFragment {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct FragmentVisitor;

        impl<'de> Visitor<'de> for FragmentVisitor {
            type Value = ThemeFragment;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a single-key map `{provider: fragment}`")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let key = map
                    .next_key::<String>()?
                    .ok_or_else(|| A::Error::custom(ModelError::MultipleFragmentKeys.to_string()))?;
                let fragment = match key.as_str() {
                    ProviderName::STYLE => ThemeFragment::Style(Box::new(map.next_value()?)),
                    ProviderName::HYPRLAND => ThemeFragment::Hyprland(map.next_value()?),
                    ProviderName::WALLPAPER => ThemeFragment::Wallpaper(map.next_value()?),
                    ProviderName::PORTAL => ThemeFragment::Portal(map.next_value()?),
                    _ => return Err(A::Error::custom(ModelError::UnknownProvider { key }.to_string())),
                };
                if map.next_key::<serde::de::IgnoredAny>()?.is_some() {
                    return Err(A::Error::custom(ModelError::MultipleFragmentKeys.to_string()));
                }
                Ok(fragment)
            }
        }

        deserializer.deserialize_map(FragmentVisitor)
    }
}

#[cfg(test)]
mod tests {
    use super::ThemeFragment;

    #[test]
    fn keyed_parse_selects_variant() {
        let fragment: ThemeFragment = toml::from_str(r#"style = { dark = {} }"#).expect("style fragment");
        assert!(matches!(fragment, ThemeFragment::Style(_)));
    }

    #[test]
    fn unknown_key_is_rejected() {
        let result: Result<ThemeFragment, _> = toml::from_str(r#"qt = { dark = {} }"#);
        assert!(result.is_err());
    }
}
