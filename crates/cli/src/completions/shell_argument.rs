use clap::Args;
use clap_complete::Shell;

/// The shell to generate completions for.
#[derive(Args, Debug)]
pub struct ShellArgument {
    /// The shell.
    #[arg(value_enum)]
    pub shell: Shell,
}
