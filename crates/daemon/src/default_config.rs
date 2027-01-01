//! First-run config seeding: when the configured `config.toml` does
//! not exist yet (fresh install, new user), the daemon writes a
//! minimal working `config.toml` plus a `themes.toml` sibling (the
//! Smearor default theme and the Halloween example) and loads those
//! instead of failing with a plain I/O error.

use crate::default_themes::DEFAULT_THEMES;
use std::fs;
use std::io;
use std::path::Path;
use theme_manager_engine::THEMES_FILE_NAME;

/// The seeded `config.toml`: `default_theme` names the seeded
/// Smearor theme; a commented `[[targets]]` documents the shape.
const DEFAULT_CONFIG: &str = include_str!("default_config.toml");

/// Writes [`DEFAULT_CONFIG`] to `path` and [`DEFAULT_THEMES`] to its
/// `themes.toml` sibling - each only when missing. Existing files
/// are left alone: a present-but-broken file stays a hard load
/// error.
pub fn seed(path: &Path) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    if !path.exists() {
        fs::write(path, DEFAULT_CONFIG)?;
    }
    let themes_path = path.with_file_name(THEMES_FILE_NAME);
    if !themes_path.exists() {
        fs::write(themes_path, DEFAULT_THEMES)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::SystemTime;
    use theme_manager_engine::Engine;

    fn fresh_dir() -> std::path::PathBuf {
        let nanos = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        std::env::temp_dir().join(format!("theme-managerd-seed-{nanos}"))
    }

    #[test]
    fn seeded_pair_loads_into_an_engine() {
        let dir = fresh_dir();
        let config_path = dir.join("config.toml");
        seed(&config_path).expect("seed writes");
        let engine = Engine::load(&config_path, None, Some(dir.join("state.json"))).expect("seeded pair loads");
        assert_eq!(engine.default_theme().map(|name| name.as_str()), Some("Smearor"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn seed_leaves_existing_files_alone() {
        let dir = fresh_dir();
        let config_path = dir.join("config.toml");
        fs::create_dir_all(&dir).expect("mkdir");
        fs::write(&config_path, "follow_enabled = false\n").expect("write marker");
        seed(&config_path).expect("seed runs");
        assert_eq!(fs::read_to_string(&config_path).expect("read"), "follow_enabled = false\n");
        assert!(dir.join(THEMES_FILE_NAME).is_file());
        let _ = fs::remove_dir_all(&dir);
    }
}
