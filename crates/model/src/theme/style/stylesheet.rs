use crate::ModelError;
use serde::Deserialize;
use serde::Deserializer;
use serde::Serialize;
use serde::Serializer;
use serde::de::Error as _;
use serde::ser::SerializeMap;
use std::path::PathBuf;

/// Where a theme's stylesheet text comes from.
///
/// Wire forms: a plain string is a file path (`stylesheet =
/// "themes/halloween.css"`, `~` is normalized at parse time); a table
/// selects explicitly (`stylesheet = { inline = "...css..." }` or
/// `{ file = "..." }`). The provider reads file contents at apply
/// time - edits take effect on the next rollout, no watcher.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StylesheetSource {
    /// CSS text carried inside the theme config.
    Inline(String),
    /// A CSS file, `~` already expanded.
    File(PathBuf),
}

impl StylesheetSource {
    /// The CSS text - `Inline` verbatim, `File` read at call time
    /// (the apply-time read §2.3 assigns to the provider; edits land
    /// on the next rollout, no watcher).
    pub fn resolve(&self) -> std::io::Result<String> {
        match self {
            StylesheetSource::Inline(css) => Ok(css.clone()),
            StylesheetSource::File(path) => std::fs::read_to_string(path),
        }
    }

    /// Normalizes `~` and `~user` prefixes via `shellexpand`.
    fn file(path: &str) -> Self {
        Self::File(PathBuf::from(shellexpand::tilde(path).into_owned()))
    }
}

impl Serialize for StylesheetSource {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            StylesheetSource::File(path) => serializer.serialize_str(&path.display().to_string()),
            StylesheetSource::Inline(css) => {
                let mut map = serializer.serialize_map(Some(1))?;
                map.serialize_entry("inline", css)?;
                map.end()
            }
        }
    }
}

impl<'de> Deserialize<'de> for StylesheetSource {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Wire {
            Path(String),
            Table { inline: Option<String>, file: Option<String> },
        }

        match Wire::deserialize(deserializer)? {
            Wire::Path(path) => Ok(StylesheetSource::file(&path)),
            Wire::Table { inline: Some(css), file: None } => Ok(StylesheetSource::Inline(css)),
            Wire::Table {
                inline: None,
                file: Some(path),
            } => Ok(StylesheetSource::file(&path)),
            Wire::Table { .. } => Err(D::Error::custom(ModelError::AmbiguousStylesheet.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::StylesheetSource;
    use std::path::PathBuf;
    use tempfile::NamedTempFile;

    #[test]
    fn plain_string_is_a_file() {
        let source: StylesheetSource = toml::from_str(r#"value = "themes/halloween.css""#)
            .map(|wrapper: Wrapper| wrapper.value)
            .expect("parse");
        assert_eq!(source, StylesheetSource::File(PathBuf::from("themes/halloween.css")));
    }

    #[test]
    fn tilde_is_normalized() {
        let source: StylesheetSource = toml::from_str(r#"value = "~/themes/x.css""#).map(|w: Wrapper| w.value).expect("parse");
        let StylesheetSource::File(path) = source else { panic!("file") };
        assert!(!path.starts_with("~"));
    }

    #[test]
    fn table_inline_is_css() {
        let source: StylesheetSource = toml::from_str(r#"value = { inline = "window { color: red }" }"#)
            .map(|w: Wrapper| w.value)
            .expect("parse");
        assert!(matches!(source, StylesheetSource::Inline(_)));
    }

    #[test]
    fn inline_resolves_verbatim() {
        let css = StylesheetSource::Inline("window { color: red }".to_string()).resolve().expect("inline");
        assert_eq!(css, "window { color: red }");
    }

    #[test]
    fn file_resolves_at_call_time() {
        let file = NamedTempFile::new().expect("tempfile");
        std::fs::write(file.path(), "window { color: blue }").expect("write");
        let css = StylesheetSource::File(file.path().to_path_buf()).resolve().expect("read");
        assert_eq!(css, "window { color: blue }");
    }

    #[derive(serde::Deserialize)]
    struct Wrapper {
        value: StylesheetSource,
    }
}
