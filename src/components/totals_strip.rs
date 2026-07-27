//! Ledger-wide totals across every day currently on screen.

use dioxus::prelude::*;

use crate::logic::{format_amount, format_signed};
use crate::models::GrandTotals;
use crate::theme::color;

#[component]
pub fn TotalsStrip(totals: GrandTotals) -> Element {
    let net_color = if totals.is_positive() {
        color::INCOME
    } else {
        color::EXPENSE
    };

    rsx! {
        section { class: "totals",
            div { class: "total-tile",
                span { class: "label", "Total income" }
                span { class: "value", style: "color: {color::INCOME};",
                    "{format_amount(totals.total_income)}"
                }
            }
            div { class: "total-tile",
                span { class: "label", "Total expense" }
                span { class: "value", style: "color: {color::EXPENSE};",
                    "{format_amount(totals.total_expense)}"
                }
            }
            div { class: "total-tile",
                span { class: "label", "Net balance" }
                span { class: "value", style: "color: {net_color};",
                    "{format_signed(totals.net_balance)}"
                }
            }
        }
    }
}
