use theme_manager_engine::EngineError;
use theme_manager_runtime::DispatchError;
use thiserror::Error;
use zbus::fdo;

/// Errors the D-Bus service maps onto `org.freedesktop.DBus.Error.*`
/// replies.
///
/// The wire mapping happens in [`From<DbusError> for fdo::Error`]:
/// malformed arguments and unknown names become `InvalidArgs`, runtime
/// failures become `Failed`.
#[derive(Debug, Error)]
pub enum DbusError {
    /// A method argument failed to parse - an unknown theme/target
    /// name, an unparsable `StyleMode`.
    #[error("invalid argument: {0}")]
    InvalidArgument(String),

    /// The engine's command channel closed - the runtime is gone.
    #[error("command channel closed - the engine runtime is gone")]
    ChannelClosed,

    /// The event broadcast ended before a confirming event arrived.
    #[error("event channel closed before confirmation")]
    EventClosed,

    /// No confirming event arrived within the confirm window.
    #[error("command produced no confirming event: {0}")]
    ConfirmTimeout(String),

    /// The engine executed the command but rejected it.
    #[error("{0}")]
    EngineRejected(String),
}

impl From<DispatchError> for DbusError {
    /// Rejections map their [`EngineError`] kind - `UnknownTheme` and
    /// `UnknownTarget` are caller input errors, everything else is a
    /// domain rejection.
    fn from(error: DispatchError) -> Self {
        match error {
            DispatchError::ChannelClosed => Self::ChannelClosed,
            DispatchError::EventClosed => Self::EventClosed,
            DispatchError::Timeout(duration) => Self::ConfirmTimeout(format!("{duration:?}")),
            DispatchError::Rejected(rejection) => match rejection {
                EngineError::UnknownTheme { theme } => Self::InvalidArgument(format!("unknown theme '{theme}'")),
                EngineError::UnknownTarget { label } => Self::InvalidArgument(format!("unknown target '{label}'")),
                other => Self::EngineRejected(other.to_string()),
            },
        }
    }
}

impl From<DbusError> for fdo::Error {
    fn from(error: DbusError) -> Self {
        match error {
            DbusError::InvalidArgument(message) => fdo::Error::InvalidArgs(message),
            error => fdo::Error::Failed(error.to_string()),
        }
    }
}
