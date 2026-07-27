//! Shared Supabase client: configuration, URL construction, and the single
//! request-execution path that every endpoint funnels through.
//!
//! Centralising execution here is what keeps `auth.rs` and `transactions.rs`
//! free of error-handling boilerplate, and guarantees that *every* response is
//! interpreted the same way — including the "read the body as text before
//! deciding success" rule that makes PostgREST errors legible.

use serde::de::DeserializeOwned;

use super::error::{ApiError, MissingVar};

const SUPABASE_URL: Option<&str> = option_env!("SUPABASE_URL");
const SUPABASE_ANON_KEY: Option<&str> = option_env!("SUPABASE_ANON_KEY");

/// Table name, overridable at compile time.
pub const TABLE: &str = match option_env!("SUPABASE_TABLE") {
    Some(table) => table,
    None => "transactions",
};

/// Validated connection settings, resolved from compile-time environment.
#[derive(Debug, Clone, Copy)]
pub struct Config {
    pub url: &'static str,
    pub anon_key: &'static str,
}

impl Config {
    pub fn from_env() -> Result<Self, ApiError> {
        let url = SUPABASE_URL
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or(ApiError::MissingConfig(MissingVar::Url))?;

        let anon_key = SUPABASE_ANON_KEY
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or(ApiError::MissingConfig(MissingVar::AnonKey))?;

        Ok(Config {
            url: url.trim_end_matches('/'),
            anon_key,
        })
    }

    /// `{url}/rest/v1/{path}` — PostgREST data endpoints.
    pub fn rest(&self, path: &str) -> String {
        format!("{}/rest/v1/{}", self.url, path)
    }

    /// `{url}/auth/v1/{path}` — GoTrue authentication endpoints.
    pub fn auth(&self, path: &str) -> String {
        format!("{}/auth/v1/{}", self.url, path)
    }
}

/// Whether the bundle carries usable credentials.
///
/// Lets the UI render a setup checklist instead of firing a request that is
/// guaranteed to fail.
pub fn is_configured() -> bool {
    Config::from_env().is_ok()
}

/// Which token authorizes a request.
#[derive(Debug, Clone, Copy)]
pub enum Auth<'a> {
    /// The public anon key. Used for login/signup, where no session exists yet.
    Anon,
    /// A user's access token. Required for anything RLS-scoped — this is what
    /// makes `auth.uid()` resolve inside a policy.
    Bearer(&'a str),
}

/// Start a request with the mandatory Supabase headers already applied.
///
/// `apikey` is always the anon key (Supabase routes on it); `Authorization`
/// carries whichever token actually authorizes the call.
pub fn request(
    method: reqwest::Method,
    url: String,
    config: &Config,
    auth: Auth<'_>,
) -> reqwest::RequestBuilder {
    let token = match auth {
        Auth::Anon => config.anon_key,
        Auth::Bearer(access_token) => access_token,
    };

    reqwest::Client::new()
        .request(method, url)
        .header("apikey", config.anon_key)
        .header("Authorization", format!("Bearer {token}"))
        .header("Accept", "application/json")
}

/// Execute a request and decode a JSON body.
///
/// The body is read as text *before* status is judged: PostgREST and GoTrue
/// both return structured JSON errors, and surfacing their `message` is far
/// more useful than a generic decode failure.
pub async fn send_json<T: DeserializeOwned>(
    builder: reqwest::RequestBuilder,
) -> Result<T, ApiError> {
    let body = send_raw(builder).await?;
    serde_json::from_str(&body).map_err(|err| ApiError::Decode(err.to_string()))
}

/// Execute a request, discarding the body. For endpoints like `logout`.
pub async fn send_discard(builder: reqwest::RequestBuilder) -> Result<(), ApiError> {
    send_raw(builder).await.map(|_| ())
}

/// Execute a request and return the raw body, mapping any non-2xx status onto
/// the most specific [`ApiError`] variant available.
async fn send_raw(builder: reqwest::RequestBuilder) -> Result<String, ApiError> {
    let response = builder
        .send()
        .await
        .map_err(|err| ApiError::Network(err.to_string()))?;

    let status = response.status().as_u16();
    let body = response
        .text()
        .await
        .map_err(|err| ApiError::Network(err.to_string()))?;

    if (200..300).contains(&status) {
        return Ok(body);
    }

    let message = extract_message(&body);

    Err(match status {
        400 | 422 => ApiError::InvalidCredentials(message),
        401 => ApiError::Unauthorized(message),
        _ => ApiError::Api { status, message },
    })
}

/// Pull the human-readable message out of a Supabase error body.
///
/// GoTrue uses `error_description` / `msg` / `message`; PostgREST uses
/// `message` alongside `hint`. Falls back to the raw body so nothing is lost.
fn extract_message(body: &str) -> String {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(body) else {
        return truncate(body);
    };

    let primary = ["error_description", "msg", "message", "error"]
        .iter()
        .find_map(|key| value.get(key).and_then(serde_json::Value::as_str));

    match primary {
        Some(message) => match value.get("hint").and_then(serde_json::Value::as_str) {
            Some(hint) => format!("{message} ({hint})"),
            None => message.to_string(),
        },
        None => truncate(body),
    }
}

/// Keep an unstructured error body from overflowing a UI card.
fn truncate(body: &str) -> String {
    const LIMIT: usize = 200;
    let trimmed = body.trim();

    if trimmed.is_empty() {
        return "no response body".to_string();
    }
    if trimmed.chars().count() <= LIMIT {
        return trimmed.to_string();
    }

    let clipped: String = trimmed.chars().take(LIMIT).collect();
    format!("{clipped}…")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_gotrue_message() {
        let body = r#"{"error":"invalid_grant","error_description":"Invalid login credentials"}"#;
        assert_eq!(extract_message(body), "Invalid login credentials");
    }

    #[test]
    fn extracts_postgrest_message_with_hint() {
        let body =
            r#"{"message":"new row violates row-level security policy","hint":"check the policy"}"#;
        assert_eq!(
            extract_message(body),
            "new row violates row-level security policy (check the policy)"
        );
    }

    #[test]
    fn falls_back_to_raw_body() {
        assert_eq!(extract_message("upstream timeout"), "upstream timeout");
        assert_eq!(extract_message("   "), "no response body");
    }

    #[test]
    fn truncates_long_bodies() {
        let long = "x".repeat(500);
        let out = extract_message(&long);
        assert!(out.ends_with('…'));
        assert_eq!(out.chars().count(), 201);
    }
}
