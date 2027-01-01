use std::path::PathBuf;

/// The file locations the engine was loaded from or was pointed at -
/// all of them are `Reload` targets.
pub(crate) struct Sources {
    /// `config.toml` source (`None` when the engine was built
    /// in-process, e.g. tests).
    pub(crate) config_path: Option<PathBuf>,
    /// The CLI `--themes` override - re-applied on `Reload`.
    pub(crate) themes_override: Option<PathBuf>,
    /// The resolved `themes.toml`.
    pub(crate) themes_path: Option<PathBuf>,
    /// `state.json` path.
    pub(crate) state_path: PathBuf,
}
