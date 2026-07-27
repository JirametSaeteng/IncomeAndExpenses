//! Per-user settings — currently the optional login PIN.
//!
//! Every call here is a PostgREST RPC (`POST /rest/v1/rpc/<fn>`) rather than a
//! table read or write. That is the whole point: `user_settings.pin_hash` is not
//! readable by the `authenticated` role at all, so the digest can never reach
//! the browser. Only these four `SECURITY DEFINER` functions can touch it, and
//! each one scopes itself to `auth.uid()` internally.
//!
//! Verification therefore happens **in Postgres**, comparing against a bcrypt
//! digest — the client only ever learns "yes" or "no".
//!
//! Note what this is and is not. The PIN is a convenience lock in front of a
//! session that already exists; by the time it is asked for, a valid JWT is
//! present. It protects against someone picking up an unlocked device, not
//! against an attacker who controls the browser. Real authorization is the
//! password plus RLS.

use reqwest::Method;
use serde::Serialize;

use super::client::{self, Auth, Config};
use super::error::ApiError;

/// Build a call to a Postgres function. The single place an RPC URL is formed.
fn rpc<B: Serialize>(
    access_token: &str,
    function: &str,
    body: &B,
) -> Result<reqwest::RequestBuilder, ApiError> {
    let config = Config::from_env()?;

    Ok(client::request(
        Method::POST,
        config.rest(&format!("rpc/{function}")),
        &config,
        Auth::Bearer(access_token),
    )
    .header("Content-Type", "application/json")
    .json(body))
}

/// Call a function and decode its return value.
async fn rpc_json<T, B>(access_token: &str, function: &str, body: &B) -> Result<T, ApiError>
where
    T: serde::de::DeserializeOwned,
    B: Serialize,
{
    client::send_json(rpc(access_token, function, body)?).await
}

/// Call a `returns void` function.
///
/// Separate from [`rpc_json`] because PostgREST answers those with an empty
/// body, which is not valid JSON and would fail to decode.
async fn rpc_discard<B: Serialize>(
    access_token: &str,
    function: &str,
    body: &B,
) -> Result<(), ApiError> {
    client::send_discard(rpc(access_token, function, body)?).await
}

/// Whether the signed-in user has a PIN configured.
///
/// Drives the login flow: no PIN means straight through to the dashboard.
pub async fn has_pin(access_token: &str) -> Result<bool, ApiError> {
    rpc_json(access_token, "has_pin", &serde_json::json!({})).await
}

/// Check a candidate PIN. `Ok(false)` is a wrong PIN, not a failure.
///
/// A user with no PIN set gets `false` too — "no PIN" must never satisfy a
/// prompt that was shown because one existed.
pub async fn verify_pin(access_token: &str, pin: &str) -> Result<bool, ApiError> {
    rpc_json(
        access_token,
        "verify_pin",
        &serde_json::json!({ "candidate": pin }),
    )
    .await
}

/// Set or replace the PIN. Postgres re-validates the 4–8 digit rule, so a
/// bypassed client-side check still cannot store a weak value.
pub async fn set_pin(access_token: &str, pin: &str) -> Result<(), ApiError> {
    rpc_discard(
        access_token,
        "set_pin",
        &serde_json::json!({ "new_pin": pin }),
    )
    .await
}

/// Remove the PIN, returning the account to password-only login.
pub async fn clear_pin(access_token: &str) -> Result<(), ApiError> {
    rpc_discard(access_token, "clear_pin", &serde_json::json!({})).await
}

/// Client-side PIN validation, mirroring the database `CHECK`.
///
/// Duplicated deliberately: the database rule is the one that matters, this one
/// exists so the user gets an instant message instead of a round trip.
pub fn validate_pin(pin: &str) -> Result<(), String> {
    let length = pin.chars().count();

    if !pin.chars().all(|c| c.is_ascii_digit()) {
        return Err("PIN must contain digits only.".to_string());
    }
    if !(4..=8).contains(&length) {
        return Err("PIN must be 4 to 8 digits.".to_string());
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_four_to_eight_digits() {
        assert!(validate_pin("1234").is_ok());
        assert!(validate_pin("12345678").is_ok());
    }

    #[test]
    fn rejects_wrong_length() {
        assert!(validate_pin("123").is_err());
        assert!(validate_pin("123456789").is_err());
        assert!(validate_pin("").is_err());
    }

    #[test]
    fn rejects_non_digits() {
        assert!(validate_pin("12a4").is_err());
        assert!(validate_pin("12 4").is_err());
    }
}
