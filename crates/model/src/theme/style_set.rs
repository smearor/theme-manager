use crate::NamedColors;
use crate::StylesheetSource;
use crate::ThemePalette;
use serde::Deserialize;
use serde::Serialize;

/// One resolved styling step for the `io.smearor.Style1` channel:
/// named colors + palette + optional stylesheet, pushed together
/// per target.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StyleSet {
    /// libadwaita/app named-color overrides (`accent_color`,
    /// `window_bg_color`, ...).
    pub named_colors: NamedColors,
    /// The 5-slot Smearor palette - merged into `named_colors` as
    /// `theme_color_1..5` before the push.
    pub palette: ThemePalette,
    /// Optional stylesheet pushed via the `Stylesheet` property.
    pub stylesheet: Option<StylesheetSource>,
}
