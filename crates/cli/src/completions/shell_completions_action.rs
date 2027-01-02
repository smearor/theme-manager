use crate::completions::shell_argument::ShellArgument;
use clap::Subcommand;

/// The `shell-completions` actions.
#[derive(Subcommand, Debug)]
pub enum ShellCompletionsAction {
    /// Prints the shell completions to stdout.
    Print(ShellArgument),
    /// Installs the shell completions - bash and zsh into the shared
    /// system dirs, fish into the user's XDG config dir.
    Install(ShellArgument),
}
