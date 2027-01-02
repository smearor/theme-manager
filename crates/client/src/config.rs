//! Client-side configuration file -
//! `~/.config/theme-manager/client.toml`.

use serde::Deserialize;
use smearor_commons_xdg::AppDirs;
use std::path::PathBuf;

/// The XDG application name - shared with the daemon so the token
/// file and config dir resolve to the same paths.
pub(crate) const APP_NAME: &str = "theme-manager";

/// Contents of the client config file - one shared file for `cli`,
/// `gtk` and every other consumer (the daemon's own config lives
/// separately in `config.toml`).
#[derive(Debug, Default, Deserialize)]
pub struct ClientConfig {
    /// Daemon endpoint (`http://host:port/graphql`).
    pub endpoint: Option<String>,
    /// Explicit Bearer token - normally unnecessary: the token file
    /// the daemon writes to `$XDG_RUNTIME_DIR` is read automatically.
    /// Useful for a daemon on another host.
    pub token: Option<String>,
}

impl ClientConfig {
    /// `~/.config/theme-manager/client.toml` - `XDG_CONFIG_HOME`
    /// aware; `None` when no config base resolves.
    pub fn config_path() -> Option<PathBuf> {
        AppDirs::new(APP_NAME).config_file("client.toml")
    }

    /// Loads the config from [`ClientConfig::config_path`]; `None`
    /// when the file is absent or unreadable.
    pub fn load() -> Option<Self> {
        let path = Self::config_path()?;
        let text = std::fs::read_to_string(path).ok()?;
        toml::from_str(&text).ok()
    }
}
