//! `theme://` read-only resources - the daemon's `config.toml` and
//! `themes.toml`. Mutations go exclusively through tools.

use rmcp::ErrorData;
use rmcp::model::Resource;
use rmcp::model::ResourceContents;
use std::path::PathBuf;

/// Resource URI serving the daemon's `config.toml`.
pub const URI_CONFIG: &str = "theme://config";

/// Resource URI serving the daemon's `themes.toml`.
pub const URI_THEMES: &str = "theme://themes";

/// The `theme://` resource set: the resolved file paths the
/// resources read - `None` paths mean the engine was built
/// in-process (tests) and the corresponding resource is not listed.
#[derive(Debug, Clone, Default)]
pub struct ThemeResources {
    /// Resolved `config.toml` (`URI_CONFIG`).
    pub config: Option<PathBuf>,
    /// Resolved `themes.toml` (`URI_THEMES`).
    pub themes: Option<PathBuf>,
}

impl ThemeResources {
    /// The resource descriptors of the present entries.
    pub(crate) fn list(&self) -> Vec<Resource> {
        let mut resources = Vec::new();
        if self.config.is_some() {
            resources.push(resource(URI_CONFIG, "config", "The daemon's config.toml"));
        }
        if self.themes.is_some() {
            resources.push(resource(URI_THEMES, "themes", "The daemon's themes.toml"));
        }
        resources
    }

    /// Reads the file behind `uri` - `NotFound` for unknown URIs and
    /// for paths the engine was built without.
    pub(crate) fn read(&self, uri: &str) -> Result<Vec<ResourceContents>, ErrorData> {
        let path = match uri {
            URI_CONFIG => self.config.as_deref(),
            URI_THEMES => self.themes.as_deref(),
            _ => None,
        };
        let Some(path) = path else {
            return Err(ErrorData::resource_not_found(format!("unknown resource '{uri}'"), None));
        };
        let text = std::fs::read_to_string(path).map_err(|err| ErrorData::internal_error(format!("failed to read {}: {err}", path.display()), None))?;
        Ok(vec![ResourceContents::text(text, uri).with_mime_type("application/toml")])
    }
}

/// Describes one `theme://` resource in `resources/list`.
fn resource(uri: &str, name: &str, description: &str) -> Resource {
    Resource::new(uri, name).with_description(description).with_mime_type("application/toml")
}
