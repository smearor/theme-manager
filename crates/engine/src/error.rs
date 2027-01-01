use theme_manager_model::Label;
use theme_manager_model::ModelError;
use theme_manager_model::ThemeName;
use thiserror::Error;

/// Errors returned by command application, config loading and
/// validation.
///
/// A rejected command emits no `DomainEvent` - callers of
/// `Engine::apply` get the error, subscribers see nothing
/// (`send_confirmed` semantics, the `wallpaperd` contract).
#[derive(Debug, Error)]
pub enum EngineError {
    /// A config, themes or state file could not be read or written.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    /// The config or themes file is not valid TOML.
    #[error("invalid TOML: {0}")]
    Parse(#[from] toml::de::Error),
    /// A domain type rejected its input.
    #[error("invalid domain value: {0}")]
    Model(#[from] ModelError),
    /// `ApplyTheme`/`PreviewTheme` named a theme absent from the
    /// registry.
    #[error("unknown theme '{theme}'")]
    UnknownTheme {
        /// The name that did not resolve.
        theme: ThemeName,
    },
    /// Two `[[themes]]` entries share a name.
    #[error("duplicate theme name '{theme}'")]
    DuplicateThemeName {
        /// The duplicated name.
        theme: ThemeName,
    },
    /// Two `[[targets]]` entries share a label.
    #[error("duplicate target label '{label}'")]
    DuplicateTargetLabel {
        /// The duplicated label.
        label: Label,
    },
    /// `default_theme` names no registered theme.
    #[error("default_theme '{theme}' is not a registered theme")]
    UnknownDefaultTheme {
        /// The unresolved default theme name.
        theme: ThemeName,
    },
    /// `ClearTargetOverrides` named a target the engine does not know.
    #[error("unknown target '{label}'")]
    UnknownTarget {
        /// The unresolved label.
        label: Label,
    },
    /// `Reload` on an engine that was not built from a config file.
    #[error("no config path - the engine was not built from a config file")]
    NoConfigPath,
    /// `ApplyTheme` reached `Engine::apply` - it is a two-stage
    /// runtime command (§2.3): the engine contributes `begin_apply`
    /// and `record_report`; provider execution happens in the
    /// runtime's async pipeline.
    #[error("`ApplyTheme` is runtime-orchestrated - use begin_apply() + record_report()")]
    ApplyThemeIsOrchestrated,
}
