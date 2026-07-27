//! Global session state, shared through Dioxus context.
//!
//! One writable signal, provided once at the root and read anywhere. Wrapping it
//! in a newtype rather than providing a bare `Signal<Option<Session>>` gives the
//! context a unique type (so it can never collide with another signal of the
//! same shape) and keeps persistence coupled to mutation: you cannot set the
//! session without also writing it to storage.

use dioxus::prelude::*;

use super::storage;
use crate::models::Session;

/// Handle to the app-wide session. `Copy`, so components can capture it in
/// event handlers without cloning ceremony.
#[derive(Clone, Copy)]
pub struct SessionState {
    inner: Signal<Option<Session>>,
}

impl SessionState {
    /// Create the state, seeded from `localStorage` so a reload keeps the user
    /// signed in. Call once, at the root.
    pub fn restore() -> Self {
        SessionState {
            inner: Signal::new(storage::load_session()),
        }
    }

    /// The current session, if signed in.
    pub fn get(&self) -> Option<Session> {
        self.inner.read().clone()
    }

    /// The access token, for handing to the `api` layer.
    pub fn access_token(&self) -> Option<String> {
        self.inner
            .read()
            .as_ref()
            .map(|session| session.access_token.clone())
    }

    pub fn is_authenticated(&self) -> bool {
        self.inner.read().is_some()
    }

    /// Adopt a new session and persist it.
    pub fn set(&mut self, session: Session) {
        storage::save_session(&session);
        self.inner.set(Some(session));
    }

    /// Drop the session locally and from storage.
    ///
    /// Deliberately independent of the network call in `api::auth::sign_out`: a
    /// failed server-side logout must never strand the user in a signed-in UI.
    pub fn clear(&mut self) {
        storage::clear_session();
        self.inner.set(None);
    }

    /// Exchange the refresh token for a fresh access token.
    ///
    /// Returns `true` if the session survived. On failure the session is
    /// cleared, which drops the user back to the login screen via the auth gate
    /// — a dead refresh token cannot be recovered from.
    ///
    /// This is the one place `state` calls into `api`. The edge is one-way
    /// (`api` never reads state), so the layering stays acyclic.
    pub async fn renew(&mut self) -> bool {
        let refresh_token = {
            let current = self.inner.read();
            match current.as_ref() {
                Some(session) => session.refresh_token.clone(),
                None => return false,
            }
            // Guard dropped here — never hold a signal borrow across an await.
        };

        match crate::api::auth::refresh(&refresh_token).await {
            Ok(session) => {
                self.set(session);
                true
            }
            Err(_) => {
                self.clear();
                false
            }
        }
    }
}

/// Provide the session at the root. Returns the handle for immediate use.
pub fn provide_session() -> SessionState {
    use_context_provider(SessionState::restore)
}

/// Read the session from context.
///
/// Panics if no provider is mounted above — that is a wiring bug, not a runtime
/// condition, so failing loudly is correct.
pub fn use_session() -> SessionState {
    use_context()
}
