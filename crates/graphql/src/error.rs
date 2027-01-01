use async_graphql::Error;
use async_graphql::ErrorExtensions;
use theme_manager_engine::EngineError;
use theme_manager_runtime::DispatchError;

/// Failure modes of the GraphQL interface.
///
/// Every variant carries a machine-readable `extensions.code` into the
/// GraphQL response (Apollo convention) so clients switch on the kind
/// instead of parsing message text - the messages stay human-readable
/// for GraphiQL and logs.
#[derive(Debug, thiserror::Error)]
pub enum GraphqlError {
    /// The `kinds` subscription filter was an explicitly empty list -
    /// omitting it means "all kinds".
    #[error("kinds must not be empty - omit it for all kinds")]
    EmptyKindsFilter,

    /// `setTheme`/`previewTheme` named a theme absent from the registry.
    #[error("unknown theme '{0}'")]
    UnknownTheme(String),

    /// `setTargetMode`/`clearTargetOverrides` named a target the
    /// engine does not know.
    #[error("unknown target '{0}'")]
    UnknownTarget(String),

    /// The `connection_init` payload missed or carried a wrong
    /// `authToken`.
    #[error("unauthorized: missing or invalid authToken in connection_init payload")]
    Unauthorized,

    /// The command channel to the engine runtime is closed.
    #[error("control channel closed - engine runtime is not running")]
    ChannelClosed,

    /// The event broadcast ended before a confirming event arrived.
    #[error("event channel closed before confirmation")]
    EventClosed,

    /// No confirming event arrived within the confirm window.
    #[error("command produced no confirming event: {0}")]
    ConfirmTimeout(String),

    /// The engine applied a command and returned a domain error.
    #[error("engine rejected the command: {0}")]
    EngineRejected(String),
}

impl GraphqlError {
    /// The `extensions.code` clients see in the GraphQL response.
    pub fn code(&self) -> &'static str {
        match self {
            Self::EmptyKindsFilter | Self::UnknownTheme(_) | Self::UnknownTarget(_) => "BAD_USER_INPUT",
            Self::Unauthorized => "UNAUTHENTICATED",
            Self::ChannelClosed | Self::EventClosed | Self::ConfirmTimeout(_) => "UNAVAILABLE",
            Self::EngineRejected(_) => "THEME_MANAGER_ERROR",
        }
    }

    /// Lifts the typed failure into a GraphQL error carrying `code` in
    /// `extensions`.
    ///
    /// Deliberately a method rather than `From`: `async_graphql::Error`
    /// has a blanket `From<T: Display>` impl that would conflict - and
    /// silently drop the `code` extension for anything converting
    /// through it.
    pub fn into_error(self) -> Error {
        let code = self.code();
        Error::new(self.to_string()).extend_with(move |_, extensions| extensions.set("code", code))
    }
}

impl From<DispatchError> for GraphqlError {
    /// Rejections map their [`EngineError`] kind - `UnknownTheme` and
    /// `UnknownTarget` are caller input errors, everything else is a
    /// domain rejection.
    fn from(error: DispatchError) -> Self {
        match error {
            DispatchError::ChannelClosed => Self::ChannelClosed,
            DispatchError::EventClosed => Self::EventClosed,
            DispatchError::Timeout(duration) => Self::ConfirmTimeout(format!("{duration:?}")),
            DispatchError::Rejected(rejection) => match rejection {
                EngineError::UnknownTheme { theme } => Self::UnknownTheme(theme.as_str().to_string()),
                EngineError::UnknownTarget { label } => Self::UnknownTarget(label.as_str().to_string()),
                other => Self::EngineRejected(other.to_string()),
            },
        }
    }
}
