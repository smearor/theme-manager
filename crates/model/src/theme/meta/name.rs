use crate::ModelError;
use serde::Deserialize;
use serde::Serialize;
use std::fmt;
use std::str::FromStr;

/// The unique name of a [`Theme`](crate::Theme) (`"Halloween"`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(try_from = "String", into = "String")]
pub struct ThemeName(String);

impl ThemeName {
    /// Creates a theme name; rejects empty or whitespace-only input.
    pub fn new(name: impl Into<String>) -> Result<Self, ModelError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(ModelError::EmptyName { kind: "ThemeName" });
        }
        Ok(Self(name))
    }

    /// The name as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for ThemeName {
    type Error = ModelError;

    fn try_from(name: String) -> Result<Self, Self::Error> {
        Self::new(name)
    }
}

impl From<ThemeName> for String {
    fn from(name: ThemeName) -> Self {
        name.0
    }
}

impl fmt::Display for ThemeName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl FromStr for ThemeName {
    type Err = ModelError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::new(value)
    }
}

// The newtype crosses the GraphQL wire as its string form - a named
// scalar so SDL documents the domain type (like `ProcessId`).
#[cfg(feature = "async-graphql")]
async_graphql::scalar!(ThemeName);

#[cfg(test)]
mod tests {
    use super::ThemeName;

    #[test]
    fn rejects_empty_names() {
        assert!(ThemeName::new("").is_err());
        assert!(ThemeName::new("   ").is_err());
    }

    #[test]
    fn accepts_a_name() {
        let name = ThemeName::new("Halloween").expect("valid name");
        assert_eq!(name.as_str(), "Halloween");
        assert_eq!(name.to_string(), "Halloween");
    }
}
