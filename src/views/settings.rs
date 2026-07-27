//! Settings screen — currently the optional login PIN.

use dioxus::prelude::*;

use crate::api;
use crate::components::{ErrorState, LoadingState};
use crate::route::Route;
use crate::state::use_session;

#[component]
pub fn Settings() -> Element {
    let mut session = use_session();

    let mut new_pin = use_signal(String::new);
    let mut confirm_pin = use_signal(String::new);
    let mut submitting = use_signal(|| false);
    let mut error = use_signal(|| Option::<String>::None);
    let mut notice = use_signal(|| Option::<String>::None);

    // Re-fetched after every mutation, so the UI reflects what the database
    // actually holds rather than what we assume we just wrote.
    let mut pin_state = use_resource(move || async move {
        match session.access_token() {
            Some(token) => api::settings::has_pin(&token).await,
            None => Ok(false),
        }
    });

    // Shared by both mutations: on an expired token, sign out rather than show
    // an error the user cannot act on — matching `AddTransaction`.
    let mut report = move |err: api::ApiError| {
        if err.is_session_expired() {
            session.clear();
            return;
        }
        error.set(Some(err.to_string()));
    };

    let save_pin = move |event: FormEvent| {
        event.prevent_default();

        if submitting() {
            return;
        }

        let candidate = new_pin();

        // Mirrors the database rule so the user gets an instant answer; Postgres
        // re-validates regardless.
        if let Err(message) = api::settings::validate_pin(&candidate) {
            error.set(Some(message));
            return;
        }
        if candidate != confirm_pin() {
            error.set(Some("The two PINs do not match.".to_string()));
            return;
        }

        let Some(token) = session.access_token() else {
            session.clear();
            return;
        };

        submitting.set(true);
        error.set(None);
        notice.set(None);

        spawn(async move {
            match api::settings::set_pin(&token, &candidate).await {
                Ok(()) => {
                    new_pin.set(String::new());
                    confirm_pin.set(String::new());
                    notice.set(Some(
                        "PIN saved. You'll be asked for it next time you sign in.".to_string(),
                    ));
                    pin_state.restart();
                }
                Err(err) => report(err),
            }
            submitting.set(false);
        });
    };

    let remove_pin = move |_| {
        if submitting() {
            return;
        }

        let Some(token) = session.access_token() else {
            session.clear();
            return;
        };

        submitting.set(true);
        error.set(None);
        notice.set(None);

        spawn(async move {
            match api::settings::clear_pin(&token).await {
                Ok(()) => {
                    notice.set(Some(
                        "PIN removed. Signing in now needs only your password.".to_string(),
                    ));
                    pin_state.restart();
                }
                Err(err) => report(err),
            }
            submitting.set(false);
        });
    };

    rsx! {
        section { class: "view-header",
            h2 { class: "view-title", "Settings" }
            Link { to: Route::Dashboard {}, class: "btn btn--ghost", "Done" }
        }

        match &*pin_state.read_unchecked() {
            // The whole form depends on whether a PIN exists — labels, button
            // text, and whether "Remove" appears — so render nothing until the
            // answer is known rather than flashing the wrong variant.
            None => rsx! { LoadingState { message: "Loading settings…" } },

            Some(Err(err)) => rsx! {
                ErrorState {
                    message: err.to_string(),
                    on_retry: Some(EventHandler::new(move |_| pin_state.restart())),
                }
            },

            Some(Ok(has_pin)) => {
                let has_pin = *has_pin;

                rsx! {
                    form { class: "form-card", onsubmit: save_pin,
                        div { class: "field",
                            span { class: "field__label", "Login PIN" }
                            p { class: "field__notice",
                                if has_pin {
                                    "A PIN is set. You're asked for it after your password each time you sign in."
                                } else {
                                    "Optional. Add a 4–8 digit PIN and you'll be asked for it after your password each time you sign in."
                                }
                            }
                        }

                        div { class: "field",
                            label { class: "field__label", r#for: "new-pin",
                                if has_pin { "New PIN" } else { "PIN" }
                            }
                            input {
                                id: "new-pin",
                                class: "input",
                                r#type: "password",
                                // Numeric keypad on mobile without revealing the
                                // digits, unlike type="number".
                                inputmode: "numeric",
                                autocomplete: "new-password",
                                value: "{new_pin}",
                                oninput: move |event| new_pin.set(event.value()),
                            }
                        }

                        div { class: "field",
                            label { class: "field__label", r#for: "confirm-pin", "Confirm PIN" }
                            input {
                                id: "confirm-pin",
                                class: "input",
                                r#type: "password",
                                inputmode: "numeric",
                                autocomplete: "new-password",
                                value: "{confirm_pin}",
                                oninput: move |event| confirm_pin.set(event.value()),
                            }
                        }

                        if let Some(message) = error() {
                            p { class: "field__error", role: "alert", "{message}" }
                        }
                        if let Some(message) = notice() {
                            p { class: "field__notice", role: "status", "{message}" }
                        }

                        button {
                            class: "btn btn--primary btn--block",
                            r#type: "submit",
                            disabled: submitting(),
                            if submitting() {
                                "Saving…"
                            } else if has_pin {
                                "Change PIN"
                            } else {
                                "Set PIN"
                            }
                        }

                        if has_pin {
                            button {
                                class: "btn btn--link",
                                r#type: "button",
                                disabled: submitting(),
                                onclick: remove_pin,
                                "Remove PIN"
                            }
                        }

                        // Stated plainly rather than buried: overstating what a
                        // PIN protects would be worse than not offering one.
                        p { class: "field__notice",
                            "A PIN is a convenience lock, not a second password — it guards \
                             against someone picking up your unlocked device. Your password \
                             and the database's row-level security are what protect your data."
                        }
                    }
                }
            }
        }
    }
}
