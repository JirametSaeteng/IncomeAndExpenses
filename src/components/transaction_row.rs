//! A single transaction line inside a day card.

use chrono::FixedOffset;
use dioxus::prelude::*;

use crate::logic::format_amount;
use crate::models::{Transaction, TransactionKind};
use crate::theme::color;

#[component]
pub fn TransactionRow(
    transaction: Transaction,
    tz: FixedOffset,
    on_delete: EventHandler<String>,
) -> Element {
    let (amount_color, prefix) = match transaction.kind {
        TransactionKind::Income => (color::INCOME, "+"),
        // U+2212 minus sign: aligns with digits better than a hyphen.
        TransactionKind::Expense => (color::EXPENSE, "−"),
    };

    let id = transaction.id.clone();
    let time = transaction.time_in(tz);

    rsx! {
        div { class: "tx-row",
            div { class: "tx-row__meta",
                div { class: "tx-row__category", "{transaction.category_or_default()}" }
                div { class: "tx-row__sub",
                    span { "{time}" }
                    if let Some(note) = transaction.note.as_deref().filter(|n| !n.trim().is_empty()) {
                        span { class: "tx-row__note", " · {note}" }
                    }
                }
            }

            div { class: "tx-row__actions",
                span {
                    class: "tx-row__amount",
                    style: "color: {amount_color};",
                    title: "{transaction.kind.label()}",
                    "{prefix}{format_amount(transaction.amount)}"
                }
                button {
                    class: "icon-btn",
                    // No confirm() dialog: a modal would block the WASM event
                    // loop. Deletion is a single row and re-addable.
                    onclick: move |_| on_delete.call(id.clone()),
                    aria_label: "Delete transaction",
                    title: "Delete",
                    "×"
                }
            }
        }
    }
}
