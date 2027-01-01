//! `config.toml` + `themes.toml` loading, discovery and validation.

#[allow(clippy::module_inception)]
mod config;
mod config_file;
mod themes_file;

pub use config::APP_NAME;
pub use config::CONFIG_FILE_NAME;
pub use config::Config;
pub use config::SYSTEM_CONFIG_DIR;
pub use config_file::ConfigFile;
pub use themes_file::THEMES_FILE_NAME;
pub use themes_file::ThemesFile;
