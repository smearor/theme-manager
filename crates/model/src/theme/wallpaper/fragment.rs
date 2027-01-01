use crate::ModelError;
use crate::PlaylistId;
use crate::SceneId;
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

impl WallpaperFragment {
    /// `true` when exactly one of scene/playlist/item is set.
    pub fn is_valid(&self) -> bool {
        self.scene.is_some() as u8 + self.playlist.is_some() as u8 + self.item.is_some() as u8 == 1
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
        let reference = WallpaperFragment {
            scene: wire.scene,
            playlist: wire.playlist,
            item: wire.item,
        };
        if !reference.is_valid() {
            return Err(D::Error::custom(ModelError::AmbiguousWallpaperFragment.to_string()));
        }
        Ok(reference)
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
