//! The `wallpaper` provider fragment: `WallpaperFragment` (exactly one of
//! scene/playlist/item) plus the wallpaperd ID NewTypes.

mod fragment;
mod id;
mod playlist_id;
mod scene_id;

pub use fragment::WallpaperFragment;
pub use id::WallpaperId;
pub use playlist_id::PlaylistId;
pub use scene_id::SceneId;
