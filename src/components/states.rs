//! Non-data states: loading, empty, error, and missing-configuration.
//!
//! Each gets its own component rather than an inline conditional. These are the
//! screens users actually hit when something is wrong, and giving them names
//! keeps them from decaying into an afterthought.

use dioxus::prelude::*;

#[component]
pub fn LoadingState(message: String) -> Element {
    rsx! {
        div { class: "state-card",
            div { class: "spinner" }
            div { class: "state-card__title", "{message}" }
        }
    }
}

#[component]
pub fn EmptyState() -> Element {
    rsx! {
        div { class: "state-card",
            div { class: "state-card__title", "No transactions yet" }
            div { class: "state-card__body",
                "Record your first income or expense and it will appear here, grouped by day."
            }
        }
    }
}

/// Error card. `on_retry` is optional: some failures (bad credentials, missing
/// build config) cannot be fixed by trying again, and offering a dead button is
/// worse than offering none.
#[component]
pub fn ErrorState(message: String, on_retry: Option<EventHandler<MouseEvent>>) -> Element {
    rsx! {
        div { class: "state-card state-card--error",
            div { class: "state-card__title", "Something went wrong" }
            div { class: "state-card__body", "{message}" }
            if let Some(handler) = on_retry {
                button {
                    class: "btn btn--primary",
                    style: "margin-top: 14px;",
                    onclick: move |event| handler.call(event),
                    "Try again"
                }
            }
        }
    }
}

/// Shown when the bundle was compiled without Supabase credentials. A retry
/// button would be pointless, so it offers the fix instead.
#[component]
pub fn SetupState(missing_var: String) -> Element {
    rsx! {
        div { class: "state-card",
            div { class: "state-card__title", "Configuration missing" }
            div { class: "state-card__body",
                "This build has no value for "
                code { "{missing_var}" }
                ". Credentials are compiled in, so set them and rebuild:"
            }
            ol { class: "setup-steps",
                li { "Copy " code { ".env.example" } " and fill in your project URL and anon key." }
                li { "Export both variables in your shell (README § Environment variables)." }
                li { "Re-run " code { "dx serve" } " — " code { "build.rs" } " forces a rebuild when they change." }
            }
        }
    }
}
