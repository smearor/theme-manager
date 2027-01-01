use crate::ModelError;
use serde::Deserialize;
use serde::Serialize;
use std::fmt;
use std::str::FromStr;

/// Reference to a `wallpaperd` item id (boundary type - the client
/// maps it to `wallpaper-engine-model`'s `WallpaperId`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct WallpaperId(String);

impl WallpaperId {
    /// Creates an item id; rejects empty input.
    pub fn new(id: impl Into<String>) -> Result<Self, ModelError> {
        let id = id.into();
        if id.trim().is_empty() {
            return Err(ModelError::EmptyName { kind: "WallpaperId" });
        }
        Ok(Self(id))
    }

    /// The id as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for WallpaperId {
    type Error = ModelError;

    fn try_from(id: String) -> Result<Self, Self::Error> {
        Self::new(id)
    }
}

impl From<WallpaperId> for String {
    fn from(id: WallpaperId) -> Self {
        id.0
    }
}

impl fmt::Display for WallpaperId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl FromStr for WallpaperId {
    type Err = ModelError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::new(value)
    }
}

// The newtype crosses the GraphQL wire as its string form - a named
// scalar so SDL documents the domain type (like `ProcessId`).
#[cfg(feature = "async-graphql")]
async_graphql::scalar!(WallpaperId);
