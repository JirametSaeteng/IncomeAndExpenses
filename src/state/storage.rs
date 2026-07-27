//! `localStorage` persistence for the session, via typed `web-sys` bindings.
//!
//! Typed bindings are allowed here; hand-written JS or `eval` is not (SKILL.md G2).
//!
//! Every operation degrades to a no-op rather than panicking: `localStorage` is
//! unavailable in private-mode Safari and when cookies are blocked, and a
//! storage failure should cost the user session persistence, not the whole app.

use crate::models::Session;

const SESSION_KEY: &str = "income_and_expenses.session";

fn local_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

/// Persist the session so a reload does not force a re-login.
pub fn save_session(session: &Session) {
    let Some(storage) = local_storage() else {
        return;
    };
    let Ok(encoded) = serde_json::to_string(session) else {
        return;
    };

    // Ignore quota errors: losing persistence is recoverable, crashing is not.
    let _ = storage.set_item(SESSION_KEY, &encoded);
}

/// Restore a persisted session, if one is present and still parseable.
///
/// A stored value that no longer matches [`Session`] (say, after a schema
/// change) is discarded rather than surfaced as an error.
pub fn load_session() -> Option<Session> {
    let storage = local_storage()?;
    let encoded = storage.get_item(SESSION_KEY).ok()??;

    match serde_json::from_str(&encoded) {
        Ok(session) => Some(session),
        Err(_) => {
            clear_session();
            None
        }
    }
}

/// Drop the persisted session. Called on sign-out and on token rejection.
pub fn clear_session() {
    if let Some(storage) = local_storage() {
        let _ = storage.remove_item(SESSION_KEY);
    }
}
