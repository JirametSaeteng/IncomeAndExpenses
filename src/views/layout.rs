//! Shared chrome for every authenticated route.
//!
//! Mounted as a router `#[layout]`, so the header survives navigation instead of
//! being remounted per screen. `Outlet` is where the matched route renders.

use dioxus::prelude::*;

use crate::components::AppHeader;
use crate::route::Route;

#[component]
pub fn AppLayout() -> Element {
    rsx! {
        main { class: "shell",
            AppHeader {}
            Outlet::<Route> {}
        }
    }
}
