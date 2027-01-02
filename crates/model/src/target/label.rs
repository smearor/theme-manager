use crate::ModelError;
use serde::Deserialize;
use serde::Serialize;
use std::fmt;
use std::str::FromStr;

/// The process-manager label a style target is addressed by
/// (`"launcher"`, `"photo-book"`). Own newtype on purpose - the model
/// does not depend on `process-manager-model`; boundary mapping
/// happens in `crates/providers` (Phase 1.2 decision).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(try_from = "String", into = "String")]
pub struct Label(String);

impl Label {
    /// Creates a label; rejects empty input.
    pub fn new(label: impl Into<String>) -> Result<Self, ModelError> {
        let label = label.into();
        if label.trim().is_empty() {
            return Err(ModelError::EmptyName { kind: "Label" });
        }
        Ok(Self(label))
    }

    /// The label as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Label {
    type Error = ModelError;

    fn try_from(label: String) -> Result<Self, Self::Error> {
        Self::new(label)
    }
}

impl From<Label> for String {
    fn from(label: Label) -> Self {
        label.0
    }
}

impl fmt::Display for Label {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl FromStr for Label {
    type Err = ModelError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::new(value)
    }
}

// The newtype crosses the GraphQL wire as its string form - a named
// scalar so SDL documents the domain type (like `ProcessId`).
#[cfg(feature = "async-graphql")]
async_graphql::scalar!(Label);

#[cfg(test)]
mod tests {
    use super::Label;

    #[test]
    fn rejects_empty_labels() {
        assert!(Label::new("").is_err());
    }

    #[test]
    fn label_round_trips() {
        let label = Label::new("launcher").expect("valid");
        assert_eq!(label.to_string(), "launcher");
    }
}
