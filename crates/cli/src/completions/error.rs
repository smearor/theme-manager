use clap_complete::Shell;
use std::io;
use thiserror::Error;

/// The failure modes of `shell-completions install`.
#[derive(Debug, Error)]
pub enum InstallShellCompletionError {
    /// The shell has no known install location.
    #[error("installing completions for {0:?} is not supported - write `shell-completions print` output yourself")]
    UnsupportedShell(Shell),
    /// The completions file could not be written.
    #[error(transparent)]
    Io(#[from] io::Error),
}
