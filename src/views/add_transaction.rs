//! Add-transaction screen: owns the network call and post-save navigation,
//! delegating all field state to [`TransactionForm`].

use dioxus::prelude::*;

use crate::api;
use crate::components::{ErrorState, TransactionForm};
use crate::models::NewTransaction;
use crate::route::Route;
use crate::state::{browser_offset, use_session};

#[component]
pub fn AddTransaction() -> Element {
    let mut session = use_session();
    let navigator = use_navigator();
    let tz = browser_offset();

    let mut submitting = use_signal(|| false);
    let mut error = use_signal(|| Option::<String>::None);

    let save = move |new_transaction: NewTransaction| {
        let Some(token) = session.access_token() else {
            session.clear();
            return;
        };

        submitting.set(true);
        error.set(None);

        spawn(async move {
            match api::transactions::create(&token, &new_transaction).await {
                Ok(_) => {
                    // Dashboard refetches on mount, so the new row is present
                    // without threading a cache invalidation through routing.
                    navigator.replace(Route::Dashboard {});
                }
                Err(err) => {
                    if err.is_session_expired() {
                        session.clear();
                    }
                    error.set(Some(err.to_string()));
                    submitting.set(false);
                }
            }
        });
    };

    rsx! {
        section { class: "view-header",
            h2 { class: "view-title", "New transaction" }
            Link { to: Route::Dashboard {}, class: "btn btn--ghost", "Cancel" }
        }

        if let Some(message) = error() {
            ErrorState { message, on_retry: None }
        }

        TransactionForm { tz, submitting: submitting(), on_submit: save }
    }
}
