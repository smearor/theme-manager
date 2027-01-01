use crate::EngineError;
use std::path::Path;

/// A type that loads itself from a file path.
///
/// One call-site contract for `config.toml`, `themes.toml`, the
/// validated [`Config`](crate::Config) and the
/// [`ThemeRegistry`](crate::ThemeRegistry): `T::load(path)` reads,
/// parses and (where applicable) validates the document.
pub trait Load: Sized {
    /// Reads and parses `path` into `Self`.
    fn load(path: impl AsRef<Path>) -> Result<Self, EngineError>;
}
