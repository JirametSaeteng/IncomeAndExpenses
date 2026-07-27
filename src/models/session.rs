//! Authentication session types (Supabase GoTrue).

use serde::{Deserialize, Serialize};

/// The authenticated user, as returned by GoTrue.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    #[serde(default)]
    pub email: Option<String>,
}

/// A live session.
///
/// `access_token` is the JWT sent as `Authorization: Bearer …` on every REST
/// call — it is what makes `auth.uid()` resolve inside RLS policies, and
/// therefore what scopes queries to this user's rows.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Session {
    pub access_token: String,
    pub refresh_token: String,
    /// Seconds the access token remains valid, counted from issue time.
    #[serde(default)]
    pub expires_in: i64,
    pub user: User,
}

impl Session {
    /// Best-effort display name for the header.
    ///
    /// GoTrue stores a synthetic address; the user thinks in usernames, so the
    /// domain is stripped back off for display.
    pub fn display_name(&self) -> &str {
        match self.user.email.as_deref() {
            Some(email) => crate::logic::from_email(email),
            None => "Signed in",
        }
    }
}

/// The credentials GoTrue expects.
///
/// The field is `email` because that is the wire contract — GoTrue has no
/// username concept. The login form collects a *username*, which
/// [`Credentials::for_username`] maps onto the synthetic address. Keeping the
/// constructor as the only public path means no caller can accidentally send a
/// raw, unnormalized username where an address is required.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Credentials {
    email: String,
    password: String,
}

impl Credentials {
    /// Build credentials from an already-normalized username.
    pub fn for_username(username: &str, password: String) -> Self {
        Credentials {
            email: crate::logic::to_email(username),
            password,
        }
    }
}
