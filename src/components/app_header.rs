//! Application header: identity, navigation, and sign-out.

use dioxus::prelude::*;

use crate::api;
use crate::route::Route;
use crate::state::use_session;

#[component]
pub fn AppHeader() -> Element {
    let mut session = use_session();
    let name = session
        .get()
        .map(|s| s.display_name().to_string())
        .unwrap_or_default();

    let sign_out = move |_| {
        let token = session.access_token();

        // Clear locally first, then tell the server. A failed network call must
        // never leave the user stuck in a signed-in UI.
        session.clear();

        if let Some(token) = token {
            spawn(async move {
                if let Err(error) = api::auth::sign_out(&token).await {
                    dioxus::logger::tracing::warn!("server-side sign-out failed: {error}");
                }
            });
        }
    };

    rsx! {
        header { class: "app-header",
            div { class: "app-header__brand",
                h1 { class: "app-title", "Expense Tracker" }
                p { class: "app-subtitle", "{name}" }
            }

            nav { class: "app-header__nav",
                Link { to: Route::Dashboard {}, class: "btn btn--ghost", "Summary" }
                Link { to: Route::AddTransaction {}, class: "btn btn--primary", "+ Add" }
                Link { to: Route::Settings {}, class: "btn btn--ghost", "Settings" }
                button { class: "btn btn--ghost", onclick: sign_out, "Sign out" }
            }
        }
    }
}
