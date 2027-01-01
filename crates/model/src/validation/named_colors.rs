use crate::ModelError;
use crate::validation::Validation;
use smearor_commons_color::Color;
use smearor_theme_model::NamedColors;

/// Every named-color value must parse into the `io.smearor.*`
/// color vocabulary (`smearor-commons-color`); Hyprland keywords
/// stay opaque strings and are not covered here.
impl Validation for NamedColors {
    type Context = str;

    fn validate(&self, owner: &str) -> Result<(), ModelError> {
        for (name, value) in self.as_map() {
            if value.parse::<Color<f64>>().is_err() {
                return Err(ModelError::InvalidNamedColor {
                    owner: owner.to_string(),
                    name: name.as_str().to_string(),
                    value: value.clone(),
                });
            }
        }
        Ok(())
    }
}
