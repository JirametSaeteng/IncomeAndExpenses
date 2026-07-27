//! Catch-all route.

use dioxus::prelude::*;

use crate::route::Route;

#[component]
pub fn NotFound(segments: Vec<String>) -> Element {
    let path = segments.join("/");

    rsx! {
        div { class: "state-card",
            div { class: "state-card__title", "Page not found" }
            div { class: "state-card__body", "Nothing lives at /{path}." }
            Link {
                to: Route::Dashboard {},
                class: "btn btn--primary",
                style: "margin-top: 14px; display: inline-block;",
                "Back to summary"
            }
        }
    }
}
