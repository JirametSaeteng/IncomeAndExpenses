//! Dashboard — fetch, aggregate, render.
//!
//! This is where the three layers meet: `api` supplies rows, `logic` folds them
//! into daily summaries, `components` render them.

use dioxus::prelude::*;

use crate::api::{self, ApiError};
use crate::components::{DailySummaryCard, EmptyState, ErrorState, LoadingState, TotalsStrip};
use crate::logic;
use crate::state::{browser_offset, use_session};

#[component]
pub fn Dashboard() -> Element {
    let mut session = use_session();
    let tz = browser_offset();

    // Re-runs whenever the access token changes (sign-in, renewal), and on
    // demand via `restart()`.
    let mut request = use_resource(move || async move {
        let mut session = session;

        let Some(token) = session.access_token() else {
            return Err(ApiError::Unauthorized("no active session".to_string()));
        };

        match api::transactions::list(&token).await {
            // A restored session often carries an access token that expired
            // while the tab was closed. Renew once and retry before giving up,
            // so a returning user is not bounced to the login form needlessly.
            Err(error) if error.is_session_expired() => {
                if !session.renew().await {
                    return Err(error);
                }
                let renewed = session
                    .access_token()
                    .ok_or_else(|| ApiError::Unauthorized("session renewal lost".to_string()))?;
                api::transactions::list(&renewed).await
            }
            outcome => outcome,
        }
    });

    // Cloning out of the signal keeps no borrow alive across the render body,
    // so the handlers below are free to write back into the same resource.
    let snapshot = request.cloned();

    let delete_transaction = move |id: String| {
        let Some(token) = session.access_token() else {
            return;
        };
        spawn(async move {
            match api::transactions::delete(&token, &id).await {
                Ok(()) => request.restart(),
                Err(error) => {
                    if error.is_session_expired() {
                        session.clear();
                    }
                    dioxus::logger::tracing::error!("delete failed: {error}");
                }
            }
        });
    };

    rsx! {
        match snapshot {
            None => rsx! { LoadingState { message: "Loading transactions" } },

            // Note: an expired session was already cleared inside the resource
            // above. Nothing here mutates state during render.
            Some(Err(error)) => {
                let retryable = error.is_retryable();
                rsx! {
                    ErrorState {
                        message: error.to_string(),
                        on_retry: retryable.then(|| EventHandler::new(move |_| request.restart())),
                    }
                }
            }

            Some(Ok(transactions)) if transactions.is_empty() => rsx! { EmptyState {} },

            Some(Ok(transactions)) => {
                // The single transformation step: raw rows → sorted daily rollups.
                let summaries = logic::aggregate_by_date(transactions, tz);
                let totals = logic::grand_totals(&summaries);

                rsx! {
                    TotalsStrip { totals }
                    section { class: "card-list",
                        for summary in summaries {
                            DailySummaryCard {
                                key: "{summary.date}",
                                summary,
                                tz,
                                on_delete: move |id| delete_transaction(id),
                            }
                        }
                    }
                }
            }
        }
    }
}
