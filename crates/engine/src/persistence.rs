use serde::Deserialize;
use serde::Serialize;
use smearor_commons_xdg::AppDirs;
use smearor_commons_xdg::load_json;
use smearor_commons_xdg::save_json;
use std::collections::BTreeMap;
use std::path::Path;
use std::path::PathBuf;
use theme_manager_model::Label;
use theme_manager_model::ThemeName;

/// The remember-state file name inside the XDG state dir.
pub const STATE_FILE_NAME: &str = "state.json";

/// The daemon's persisted remember-state at
/// `~/.local/state/theme-manager/state.json` (§15).
///
/// Loading and saving are soft-fail (`smearor-commons-xdg`
/// `load_json`/`save_json`): a missing or corrupt file yields
/// `Default`, a failed save logs a warning - persistence never
/// breaks an apply.
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PersistedState {
    /// The last applied theme - restored into `current_theme` at
    /// load; the convergence re-apply lands in Phase 8.3.
    pub current_theme: Option<ThemeName>,
    /// The last theme each `remember`/`follow` target received, for
    /// respawned apps.
    pub remembered: BTreeMap<Label, ThemeName>,
}

impl PersistedState {
    /// `$XDG_STATE_HOME/theme-manager/state.json` with the
    /// `~/.local/state` fallback.
    pub fn default_path() -> PathBuf {
        AppDirs::new(crate::config::APP_NAME)
            .state_file(STATE_FILE_NAME)
            .unwrap_or_else(|| PathBuf::from(STATE_FILE_NAME))
    }

    /// Loads `path`, defaulting on a missing or corrupt file.
    pub fn load(path: &Path) -> Self {
        load_json(path)
    }

    /// Writes pretty JSON, creating the parent dir; failures only
    /// warn.
    pub fn save(&self, path: &Path) {
        save_json(path, self)
    }
}

#[cfg(test)]
mod tests {
    use super::PersistedState;
    use theme_manager_model::Label;
    use theme_manager_model::ThemeName;

    #[test]
    fn save_then_load_round_trips() {
        let path = std::env::temp_dir().join(format!("theme-manager-state-{}.json", std::process::id()));
        let mut state = PersistedState {
            current_theme: Some(ThemeName::new("Halloween").expect("name")),
            remembered: Default::default(),
        };
        state
            .remembered
            .insert(Label::new("launcher").expect("label"), ThemeName::new("Halloween").expect("name"));
        state.save(&path);
        assert_eq!(PersistedState::load(&path), state);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn load_defaults_on_missing_file() {
        let path = std::env::temp_dir().join(format!("theme-manager-state-missing-{}.json", std::process::id()));
        assert_eq!(PersistedState::load(&path), PersistedState::default());
    }
}
