use crate::ModelError;
use crate::NamedColors;
use crate::StylesheetSource;
use crate::ThemePalette;
use crate::Validation;
use serde::Deserialize;
use serde::Serialize;
use tracing::warn;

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

/// A style set validates its named colors; a missing `stylesheet`
/// file is a warning, not an error - files may appear later.
impl Validation for StyleSet {
    type Context = str;

    fn validate(&self, owner: &str) -> Result<(), ModelError> {
        self.named_colors.validate(owner)?;
        if let Some(StylesheetSource::File(path)) = &self.stylesheet
            && !path.exists()
        {
            warn!(owner, path = %path.display(), "stylesheet file does not exist (yet)");
        }
        Ok(())
    }
}
