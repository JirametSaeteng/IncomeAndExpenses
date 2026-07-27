//! One error type for every network failure mode, modelled as data.
//!
//! Errors are an enum rather than a `String` so that adding a failure mode is a
//! compile error at each match site instead of a silent fallthrough. `Display`
//! carries an actionable hint — the message goes straight to the user.

/// Which credentials were missing at build time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MissingVar {
    Url,
    AnonKey,
}

impl MissingVar {
    pub const fn name(self) -> &'static str {
        match self {
            MissingVar::Url => "SUPABASE_URL",
            MissingVar::AnonKey => "SUPABASE_ANON_KEY",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ApiError {
    /// Credentials were not present when the bundle was compiled.
    MissingConfig(MissingVar),
    /// The request never completed: offline, DNS failure, or a CORS rejection.
    Network(String),
    /// Email or password rejected by GoTrue.
    InvalidCredentials(String),
    /// The access token is missing, expired, or revoked — the caller should
    /// sign the user out rather than retry.
    Unauthorized(String),
    /// Any other non-2xx response.
    Api { status: u16, message: String },
    /// The body arrived but did not match the expected shape.
    Decode(String),
}

impl ApiError {
    /// Whether the session should be discarded in response to this error.
    ///
    /// Drives automatic sign-out: retrying with a dead token cannot succeed.
    pub fn is_session_expired(&self) -> bool {
        matches!(self, ApiError::Unauthorized(_))
    }

    /// Whether a retry button makes sense. Missing build config and bad
    /// credentials both need human action first.
    pub fn is_retryable(&self) -> bool {
        matches!(
            self,
            ApiError::Network(_) | ApiError::Api { .. } | ApiError::Decode(_)
        )
    }
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ApiError::MissingConfig(var) => write!(
                f,
                "`{}` was not set at build time. Export it and rebuild — see README.md § Environment variables.",
                var.name()
            ),
            ApiError::Network(msg) => write!(
                f,
                "Could not reach Supabase: {msg}. Check your connection and the project URL."
            ),
            ApiError::InvalidCredentials(msg) => write!(f, "{msg}"),
            ApiError::Unauthorized(msg) => write!(f, "Your session has expired: {msg}"),
            ApiError::Api { status, message } => {
                let hint = match status {
                    403 => " (check the table's RLS policy)",
                    404 => " (does the table exist and is it exposed via the REST API?)",
                    409 => " (a database constraint rejected this row)",
                    _ => "",
                };
                write!(f, "Supabase returned {status}{hint}: {message}")
            }
            ApiError::Decode(msg) => write!(
                f,
                "Response did not match the expected schema: {msg}. Confirm the column names match `models/`."
            ),
        }
    }
}

impl std::error::Error for ApiError {}
