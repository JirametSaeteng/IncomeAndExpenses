//! Supabase GoTrue authentication.
//!
//! The access token returned here is what scopes every subsequent REST query to
//! the signed-in user: RLS policies compare `auth.uid()` against the row's
//! `user_id`, and `auth.uid()` is derived from this JWT. Without it, the anon
//! key alone sees nothing.

use reqwest::Method;

use super::client::{self, Auth, Config};
use super::error::ApiError;
use crate::models::{Credentials, Session};

/// Exchange email + password for a session.
pub async fn sign_in(credentials: &Credentials) -> Result<Session, ApiError> {
    let config = Config::from_env()?;

    let builder = client::request(
        Method::POST,
        config.auth("token?grant_type=password"),
        &config,
        Auth::Anon,
    )
    .json(credentials);

    client::send_json(builder).await
}

/// Register a new user.
///
/// If the project has email confirmation enabled, the response contains a user
/// but no usable tokens — hence `Option<Session>`, so the caller can tell the
/// user to check their inbox instead of silently appearing to fail.
pub async fn sign_up(credentials: &Credentials) -> Result<Option<Session>, ApiError> {
    let config = Config::from_env()?;

    let builder =
        client::request(Method::POST, config.auth("signup"), &config, Auth::Anon).json(credentials);

    let value: serde_json::Value = client::send_json(builder).await?;

    // A confirmation-required signup returns the user object with no tokens.
    if value.get("access_token").is_none() {
        return Ok(None);
    }

    serde_json::from_value(value)
        .map(Some)
        .map_err(|err| ApiError::Decode(err.to_string()))
}

/// Revoke the session server-side.
///
/// Local state is cleared regardless of the outcome — a failed logout must never
/// strand the user in a signed-in UI, so callers treat this as best-effort.
pub async fn sign_out(access_token: &str) -> Result<(), ApiError> {
    let config = Config::from_env()?;

    let builder = client::request(
        Method::POST,
        config.auth("logout"),
        &config,
        Auth::Bearer(access_token),
    );

    client::send_discard(builder).await
}

/// Trade a refresh token for a fresh session.
///
/// Called when a restored session is rejected on first use, so a returning user
/// is not bounced to the login form for a merely-stale access token.
pub async fn refresh(refresh_token: &str) -> Result<Session, ApiError> {
    let config = Config::from_env()?;

    let builder = client::request(
        Method::POST,
        config.auth("token?grant_type=refresh_token"),
        &config,
        Auth::Anon,
    )
    .json(&serde_json::json!({ "refresh_token": refresh_token }));

    client::send_json(builder).await
}
