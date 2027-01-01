use crate::ModelError;
use crate::PlaylistId;
use crate::SceneId;
use crate::Validation;
use crate::WallpaperId;
use serde::Deserialize;
use serde::Deserializer;
use serde::Serialize;
use serde::de::Error as _;

/// Which `wallpaperd` object a theme activates (`scene`,
/// `playlist` or a single `item` - exactly one).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WallpaperFragment {
    /// A scene to activate via `set_scene`.
    pub scene: Option<SceneId>,
    /// A playlist to activate via `set_playlist`.
    pub playlist: Option<PlaylistId>,
    /// A single item to select via `select`.
    pub item: Option<WallpaperId>,
}

/// Exactly-one-of scene/playlist/item is the fragment's core
/// invariant; deserialization enforces it immediately, this
/// re-checks it for fragments that bypassed serde (programmatic
/// construction, derived styles). Object existence is an apply-time
/// concern - it lives in `wallpaperd`'s state, not in the theme
/// file (§17.5.2).
impl Validation for WallpaperFragment {
    type Context = str;

    fn validate(&self, _owner: &str) -> Result<(), ModelError> {
        let selected = [self.scene.is_some(), self.playlist.is_some(), self.item.is_some()]
            .into_iter()
            .filter(|set| *set)
            .count();
        if selected != 1 {
            return Err(ModelError::AmbiguousWallpaperFragment);
        }
        Ok(())
    }
}

impl<'de> Deserialize<'de> for WallpaperFragment {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Default, Deserialize)]
        #[serde(default)]
        struct Wire {
            scene: Option<SceneId>,
            playlist: Option<PlaylistId>,
            item: Option<WallpaperId>,
        }
        let wire = Wire::deserialize(deserializer)?;
        let fragment = WallpaperFragment {
            scene: wire.scene,
            playlist: wire.playlist,
            item: wire.item,
        };
        fragment.validate("wallpaper fragment").map_err(D::Error::custom)?;
        Ok(fragment)
    }
}

#[cfg(test)]
mod tests {
    use super::WallpaperFragment;

    #[test]
    fn single_selection_parses() {
        let reference: WallpaperFragment = toml::from_str(r#"scene = "Halloween""#).expect("scene ref");
        assert_eq!(reference.scene.map(|id| id.as_str().to_string()), Some("Halloween".to_string()));
    }

    #[test]
    fn missing_selection_fails() {
        let result: Result<WallpaperFragment, _> = toml::from_str("");
        assert!(result.is_err());
    }

    #[test]
    fn two_selections_fail() {
        let result: Result<WallpaperFragment, _> = toml::from_str("scene = \"A\"\nplaylist = \"B\"");
        assert!(result.is_err());
    }
}
