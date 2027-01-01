use theme_manager_model::NamedColors;
use theme_manager_model::WallpaperId;

/// The last follow derivation - the dedupe marker: a repeat of the
/// same wallpaper with the same colors does not re-emit.
pub(crate) struct Derivation {
    /// The wallpaper item the colors were derived from.
    wallpaper: WallpaperId,
    /// The derived named colors.
    colors: NamedColors,
}

impl Derivation {
    /// A derivation marker for `item` + `colors`.
    pub(crate) fn new(wallpaper: WallpaperId, colors: NamedColors) -> Self {
        Self { wallpaper, colors }
    }

    /// `true` when `item` + `colors` repeat this derivation.
    pub(crate) fn is_repeat_of(&self, wallpaper: &WallpaperId, colors: &NamedColors) -> bool {
        &self.wallpaper == wallpaper && &self.colors == colors
    }
}
