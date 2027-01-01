use smearor_commons_daemon::AuthToken;

/// Authentication for the HTTP interfaces (GraphQL, later MCP
/// streamable HTTP).
///
/// `token == None` means authentication is disabled - every request
/// passes; the bind address remains the only boundary. With a token,
/// requests must present it as `Authorization: Bearer <token>` (plain
/// HTTP) or an equivalent transport payload (WS `connection_init`).
///
/// The D-Bus interface does not use this type - the session bus is
/// already the trust boundary.
#[derive(Clone)]
pub struct InterfaceAuth {
    /// The ephemeral session token clients must present; `None`
    /// disables authentication.
    pub token: Option<AuthToken>,
}

impl InterfaceAuth {
    /// Whether an `Authorization` header value carries
    /// `Bearer <token>` matching the session token. Open access when
    /// no token was configured.
    pub fn accepts_bearer(&self, authorization: Option<&str>) -> bool {
        let Some(token) = &self.token else {
            return true;
        };
        authorization
            .and_then(|value| value.strip_prefix("Bearer "))
            .is_some_and(|given| given == token.as_str())
    }

    /// Whether a raw token value matches the session token - for
    /// transports that carry the credential outside an HTTP header
    /// (e.g. the WS `connection_init` `authToken` field).
    pub fn accepts_token(&self, token: Option<&str>) -> bool {
        let Some(expected) = &self.token else {
            return true;
        };
        token.is_some_and(|given| given == expected.as_str())
    }
}
