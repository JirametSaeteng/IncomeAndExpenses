//! Root component: global styles, global state, and the authentication gate.

use dioxus::prelude::*;

use crate::route::Route;
use crate::state;
use crate::theme;
use crate::views::Login;

#[component]
pub fn App() -> Element {
    // Provided once, at the root; read anywhere below via `state::use_session`.
    // Seeded from localStorage, so a reload keeps the user signed in.
    let session = state::provide_session();

    rsx! {
        // The stylesheet is a Rust constant, injected into <head> at mount.
        // There is no .css file in this project — see SKILL.md G1/G4.
        document::Style { {theme::GLOBAL_CSS} }

        // Auth gate sits *above* the router: routes only exist for a signed-in
        // user, which removes redirect-loop handling from every view. The URL is
        // left untouched, so a deep link resolves once authentication succeeds.
        if session.is_authenticated() {
            Router::<Route> {}
        } else {
            Login {}
        }
    }
}
