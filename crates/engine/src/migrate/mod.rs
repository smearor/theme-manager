//! `themes.toml` migration (§4.1): the launcher-era format
//! (`configs/services/themes.toml`) → the theme-manager schema.

mod converter;
mod old_file;

pub use converter::MigrationReport;
pub use converter::migrate_themes;
pub use old_file::OldThemesFile;
