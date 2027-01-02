//! `Commands` - the `theme-ctl` subcommands, one per GraphQL
//! query/mutation/subscription of the daemon's schema.

use crate::completions::ShellCompletionsAction;
use clap::Subcommand;
use theme_manager_model::Label;
use theme_manager_model::StyleMode;
use theme_manager_model::ThemeName;

/// Top-level subcommands of `theme-ctl`.
#[derive(Debug, Subcommand)]
pub enum Commands {
    /// All configured themes (query `themes`) - `--verbose`
    /// prints one detail block per theme.
    List {
        /// Per-theme detail projection instead of the table.
        #[arg(short, long)]
        verbose: bool,
    },
    /// The currently applied theme and effective mode (queries
    /// `current` + `snapshot`) - `--verbose` prints the complete
    /// state projection.
    Current {
        /// The full `ThemeSnapshot` projection instead of the
        /// one-line summary.
        #[arg(short, long)]
        verbose: bool,
    },
    /// The complete state projection - themes, effective mode,
    /// follow switch, targets, last rollout (query `snapshot`).
    Snapshot,
    /// Apply theme NAME - rolls out through all providers and
    /// resolves once `ThemeApplied` reports the rollout (mutation
    /// `setTheme`).
    Set {
        /// The theme to apply.
        #[arg(value_parser = |name: &str| name.parse::<ThemeName>())]
        name: ThemeName,
    },
    /// Compute theme NAME's `ApplyPlan` without applying it - the
    /// resolved fragments and provider steps a `set` would run
    /// (mutation `previewTheme`).
    Preview {
        /// The theme to preview.
        #[arg(value_parser = |name: &str| name.parse::<ThemeName>())]
        name: ThemeName,
    },
    /// Set target LABEL's participation MODE - `none`, `fixed`,
    /// `remember` or `follow` (mutation `setTargetMode`).
    Mode {
        /// The style target's PM label.
        #[arg(value_parser = |label: &str| label.parse::<Label>())]
        label: Label,
        /// The participation mode - `FromStr` is pinned explicitly so
        /// the io.smearor.Style1 vocabulary applies.
        #[arg(value_parser = |mode: &str| mode.parse::<StyleMode>())]
        mode: StyleMode,
    },
    /// Switch the wallpaper-hint follow pipeline (mutation
    /// `setFollowEnabled`).
    Follow {
        /// on or off.
        #[arg(value_parser = clap::builder::BoolishValueParser::new(), action = clap::ArgAction::Set)]
        enabled: bool,
    },
    /// Clear target LABEL's permanently remembered named-color
    /// overrides (mutation `clearTargetOverrides`).
    #[command(visible_alias = "clear-overrides")]
    Clear {
        /// The style target's PM label.
        #[arg(value_parser = |label: &str| label.parse::<Label>())]
        label: Label,
    },
    /// Reload `config.toml` and `themes.toml` (mutation `reload`).
    Reload,
    /// Stream the daemon's domain events until interrupted
    /// (subscription `themeEvents`).
    Watch,
    /// Stream the snapshot after every state change (subscription
    /// `stateChanged`).
    WatchState,
    /// Print or install shell completions - runs locally, needs no
    /// daemon.
    #[command(subcommand)]
    ShellCompletions(ShellCompletionsAction),
}
