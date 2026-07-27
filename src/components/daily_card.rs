//! One card per calendar day: headline figures plus the day's transactions.

use chrono::FixedOffset;
use dioxus::prelude::*;

use super::transaction_row::TransactionRow;
use crate::logic::{format_amount, format_signed};
use crate::models::DailySummary;
use crate::theme::color;

#[component]
pub fn DailySummaryCard(
    summary: DailySummary,
    tz: FixedOffset,
    on_delete: EventHandler<String>,
) -> Element {
    let heading = summary.date.format("%a, %d %b %Y").to_string();
    let count = summary.transaction_count;
    let noun = if count == 1 {
        "transaction"
    } else {
        "transactions"
    };
    let net_color = if summary.is_positive() {
        color::INCOME
    } else {
        color::EXPENSE
    };

    rsx! {
        article { class: "day-card",
            header { class: "day-card__head",
                span { class: "day-card__date", "{heading}" }
                span { class: "day-card__count", "{count} {noun}" }
            }

            div { class: "day-card__figures",
                div { class: "figure figure--income",
                    span { class: "label", "Income" }
                    span { class: "value", style: "color: {color::INCOME};",
                        "{format_amount(summary.total_income)}"
                    }
                }
                div { class: "figure figure--expense",
                    span { class: "label", "Expense" }
                    span { class: "value", style: "color: {color::EXPENSE};",
                        "{format_amount(summary.total_expense)}"
                    }
                }
                div { class: "figure",
                    span { class: "label", "Net" }
                    span { class: "value", style: "color: {net_color};",
                        "{format_signed(summary.net_balance)}"
                    }
                }
            }

            div { class: "tx-list",
                for transaction in summary.transactions.iter() {
                    TransactionRow {
                        key: "{transaction.id}",
                        transaction: transaction.clone(),
                        tz,
                        on_delete,
                    }
                }
            }
        }
    }
}
