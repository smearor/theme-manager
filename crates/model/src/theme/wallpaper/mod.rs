//! The `wallpaper` provider fragment: `WallpaperRef` (exactly one of
//! scene/playlist/item) plus the wallpaperd ID NewTypes.

mod id;
mod playlist_id;
mod scene_id;
#[allow(clippy::module_inception)]
mod wallpaper;

pub use id::WallpaperId;
pub use playlist_id::PlaylistId;
pub use scene_id::SceneId;
pub use wallpaper::WallpaperRef;
