//! Application routes.
//!
//! Routes are declared in one place as a typed enum, so a link to a screen that
//! does not exist is a compile error rather than a runtime 404. Navigation goes
//! through `Link { to: Route::… }` or `navigator().push(Route::…)`.
//!
//! These routes are only mounted for a signed-in user — `app::App` gates on the
//! session before the router exists. A deep link followed while logged out
//! therefore lands on the login screen and resolves afterwards, because the URL
//! is preserved across that transition.

use dioxus::prelude::*;

use crate::views::{AddTransaction, AppLayout, Dashboard, NotFound, Settings};

#[derive(Routable, Clone, PartialEq, Debug)]
#[rustfmt::skip]
pub enum Route {
    #[layout(AppLayout)]
        #[route("/")]
        Dashboard {},

        #[route("/add")]
        AddTransaction {},

        #[route("/settings")]
        Settings {},

        #[route("/:..segments")]
        NotFound { segments: Vec<String> },
}
