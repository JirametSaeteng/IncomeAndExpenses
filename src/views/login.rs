//! Authentication screen — the gate in front of every route.
//!
//! Rendered by `app::App` when there is no session, so it sits outside the
//! router. The URL is untouched, which means a deep link followed while signed
//! out resolves correctly once authentication succeeds.
//!
//! Login is username + password. The username is mapped onto a synthetic email
//! by `logic::username` because GoTrue identifies users by address — see that
//! module for why.
//!
//! ## The PIN step
//!
//! A successful password login does **not** immediately commit the session. If
//! the account has a PIN, the new session is parked in `pending` and the PIN
//! form is shown; only a verified PIN calls `session.set`. Keeping the session
//! uncommitted is what makes the gate real — `app::App` treats "has session" as
//! "fully authenticated", so an unverified user never reaches a route, and
//! nothing is written to `localStorage` for a half-finished login.

use dioxus::prelude::*;

use crate::api;
use crate::components::SetupState;
use crate::logic;
use crate::models::{Credentials, Session};
use crate::state::use_session;

/// Which form the user is looking at.
#[derive(Clone, Copy, PartialEq)]
enum Mode {
    SignIn,
    SignUp,
}

impl Mode {
    fn title(self) -> &'static str {
        match self {
            Mode::SignIn => "Sign in",
            Mode::SignUp => "Create an account",
        }
    }

    fn toggle_prompt(self) -> &'static str {
        match self {
            Mode::SignIn => "Need an account? Sign up",
            Mode::SignUp => "Already have an account? Sign in",
        }
    }

    fn flipped(self) -> Self {
        match self {
            Mode::SignIn => Mode::SignUp,
            Mode::SignUp => Mode::SignIn,
        }
    }
}

#[component]
pub fn Login() -> Element {
    let mut session = use_session();

    let mut mode = use_signal(|| Mode::SignIn);
    let mut username = use_signal(String::new);
    let mut password = use_signal(String::new);
    // Sign-up only. Kept out of `Credentials` deliberately: it is a typo guard,
    // not a credential, and never leaves the browser.
    let mut confirm_password = use_signal(String::new);
    let mut pin = use_signal(String::new);
    let mut submitting = use_signal(|| false);
    let mut error = use_signal(|| Option::<String>::None);

    // A session that passed the password step but still owes a PIN. Held here
    // rather than in global state so an unverified login cannot reach a route.
    let mut pending = use_signal(|| Option::<Session>::None);

    // Credentials are compiled in; without them every request fails identically,
    // so show the fix instead of an unexplained login failure.
    if !api::is_configured() {
        let missing = api::client::Config::from_env()
            .err()
            .map(|err| match err {
                api::ApiError::MissingConfig(var) => var.name().to_string(),
                _ => "SUPABASE_URL".to_string(),
            })
            .unwrap_or_default();

        return rsx! {
            main { class: "shell shell--narrow",
                SetupState { missing_var: missing }
            }
        };
    }

    let submit_credentials = move |event: FormEvent| {
        // Prevent the native form navigation, which would reload the bundle.
        event.prevent_default();

        if submitting() {
            return;
        }

        // Normalization happens before anything is sent, so `Alice` and `alice`
        // resolve to one account.
        let name = match logic::normalize(&username()) {
            Ok(name) => name,
            Err(invalid) => {
                error.set(Some(invalid.to_string()));
                return;
            }
        };

        let secret = password();
        if secret.is_empty() {
            error.set(Some("Enter a password.".to_string()));
            return;
        }

        // Only when creating an account. A mistyped password on an existing
        // account just fails to authenticate; a mistyped one at signup would
        // lock the user out of an account they cannot recover — there is no
        // password reset, because the addresses are undeliverable.
        if mode() == Mode::SignUp && secret != confirm_password() {
            error.set(Some("The two passwords do not match.".to_string()));
            return;
        }

        let credentials = Credentials::for_username(&name, secret);

        submitting.set(true);
        error.set(None);

        spawn(async move {
            let outcome = match mode() {
                Mode::SignIn => api::auth::sign_in(&credentials).await.map(Some),
                Mode::SignUp => api::auth::sign_up(&credentials).await,
            };

            match outcome {
                // Signup with email confirmation enabled: no tokens. Synthetic
                // addresses are undeliverable, so that mail can never arrive —
                // say so plainly instead of pointing at an inbox.
                Ok(None) => {
                    error.set(Some(
                        "Account created, but the project requires email confirmation — \
                         which cannot work with username logins. Disable \
                         Authentication → Sign In / Providers → Email → Confirm email \
                         in the Supabase dashboard, then sign in."
                            .to_string(),
                    ));
                    mode.set(Mode::SignIn);
                }

                Ok(Some(new_session)) => {
                    // A brand-new account has no PIN, so skip the lookup.
                    if mode() == Mode::SignUp {
                        session.set(new_session);
                        submitting.set(false);
                        return;
                    }

                    match api::settings::has_pin(&new_session.access_token).await {
                        Ok(true) => {
                            password.set(String::new());
                            pending.set(Some(new_session));
                        }
                        Ok(false) => session.set(new_session),
                        // Don't strand a user who authenticated correctly just
                        // because the lookup failed; the PIN is a convenience
                        // lock, not the authorization boundary.
                        Err(err) => {
                            dioxus::logger::tracing::warn!("PIN lookup failed: {err}");
                            session.set(new_session);
                        }
                    }
                }

                Err(err) => error.set(Some(err.to_string())),
            }

            submitting.set(false);
        });
    };

    let submit_pin = move |event: FormEvent| {
        event.prevent_default();

        if submitting() {
            return;
        }

        let Some(parked) = pending() else {
            return;
        };
        let candidate = pin();

        if candidate.is_empty() {
            error.set(Some("Enter your PIN.".to_string()));
            return;
        }

        submitting.set(true);
        error.set(None);

        spawn(async move {
            match api::settings::verify_pin(&parked.access_token, &candidate).await {
                Ok(true) => {
                    pin.set(String::new());
                    pending.set(None);
                    session.set(parked);
                }
                Ok(false) => {
                    pin.set(String::new());
                    error.set(Some("Incorrect PIN.".to_string()));
                }
                Err(err) => error.set(Some(err.to_string())),
            }

            submitting.set(false);
        });
    };

    let cancel_pin = move |_| {
        pending.set(None);
        pin.set(String::new());
        password.set(String::new());
        error.set(None);
    };

    // PIN step: the password is already verified, so this replaces the form
    // rather than extending it.
    if let Some(parked) = pending() {
        return rsx! {
            main { class: "shell shell--narrow",
                div { class: "auth-card",
                    h1 { class: "app-title", "Enter your PIN" }
                    p { class: "app-subtitle", "Signed in as {parked.display_name()}." }

                    form { onsubmit: submit_pin,
                        div { class: "field",
                            label { class: "field__label", r#for: "pin", "PIN" }
                            input {
                                id: "pin",
                                class: "input",
                                r#type: "password",
                                // Prompts a numeric keypad on mobile without
                                // revealing the digits, unlike type="number".
                                inputmode: "numeric",
                                autocomplete: "one-time-code",
                                value: "{pin}",
                                oninput: move |event| pin.set(event.value()),
                            }
                        }

                        if let Some(message) = error() {
                            p { class: "field__error", role: "alert", "{message}" }
                        }

                        button {
                            class: "btn btn--primary btn--block",
                            r#type: "submit",
                            disabled: submitting(),
                            if submitting() { "Checking…" } else { "Unlock" }
                        }
                    }

                    button {
                        class: "btn btn--link",
                        onclick: cancel_pin,
                        "Use a different account"
                    }
                }
            }
        };
    }

    rsx! {
        main { class: "shell shell--narrow",
            div { class: "auth-card",
                h1 { class: "app-title", "Expense Tracker" }
                p { class: "app-subtitle", "{mode().title()} to view your ledger." }

                form { onsubmit: submit_credentials,
                    div { class: "field",
                        label { class: "field__label", r#for: "username", "Username" }
                        input {
                            id: "username",
                            class: "input",
                            r#type: "text",
                            autocomplete: "username",
                            autocapitalize: "none",
                            spellcheck: false,
                            value: "{username}",
                            oninput: move |event| username.set(event.value()),
                        }
                    }

                    div { class: "field",
                        label { class: "field__label", r#for: "password", "Password" }
                        input {
                            id: "password",
                            class: "input",
                            r#type: "password",
                            autocomplete: if mode() == Mode::SignIn { "current-password" } else { "new-password" },
                            value: "{password}",
                            oninput: move |event| password.set(event.value()),
                        }
                    }

                    if mode() == Mode::SignUp {
                        div { class: "field",
                            label { class: "field__label", r#for: "confirm-password", "Confirm password" }
                            input {
                                id: "confirm-password",
                                class: "input",
                                r#type: "password",
                                autocomplete: "new-password",
                                value: "{confirm_password}",
                                oninput: move |event| confirm_password.set(event.value()),
                            }
                        }
                    }

                    if let Some(message) = error() {
                        p { class: "field__error", role: "alert", "{message}" }
                    }

                    button {
                        class: "btn btn--primary btn--block",
                        r#type: "submit",
                        disabled: submitting(),
                        if submitting() { "Working…" } else { "{mode().title()}" }
                    }
                }

                button {
                    class: "btn btn--link",
                    onclick: move |_| {
                        error.set(None);
                        // Cleared on the way out: the field is hidden in
                        // sign-in mode, so a stale value would be invisible and
                        // could block a later signup with a mismatch the user
                        // cannot see.
                        confirm_password.set(String::new());
                        mode.set(mode().flipped());
                    },
                    "{mode().toggle_prompt()}"
                }
            }
        }
    }
}
