//! Controlled form for creating a transaction.
//!
//! The component owns field state and validation but performs **no I/O**: it
//! hands a validated [`NewTransaction`] to its parent through `on_submit`. That
//! keeps the network call in the view layer, where routing and session live, and
//! leaves this component trivially reusable for an "edit" screen later.

use chrono::{FixedOffset, NaiveDate, TimeZone, Utc};
use dioxus::prelude::*;

use crate::models::{NewTransaction, TransactionKind};

#[component]
pub fn TransactionForm(
    tz: FixedOffset,
    submitting: bool,
    on_submit: EventHandler<NewTransaction>,
) -> Element {
    let today = Utc::now().with_timezone(&tz).date_naive();

    let mut kind = use_signal(|| TransactionKind::Expense);
    let mut amount_input = use_signal(String::new);
    let mut date_input = use_signal(|| today.format("%Y-%m-%d").to_string());
    let mut category_input = use_signal(String::new);
    let mut note_input = use_signal(String::new);
    let mut error = use_signal(|| Option::<String>::None);

    let submit = move |event: FormEvent| {
        // Without this the browser performs a native form navigation and
        // reloads the WASM bundle mid-submit.
        event.prevent_default();

        if submitting {
            return;
        }

        let amount = match parse_amount(&amount_input()) {
            Ok(value) => value,
            Err(message) => {
                error.set(Some(message));
                return;
            }
        };

        let Ok(date) = NaiveDate::parse_from_str(&date_input(), "%Y-%m-%d") else {
            error.set(Some("Pick a valid date.".to_string()));
            return;
        };

        error.set(None);
        on_submit.call(NewTransaction {
            occurred_at: to_utc_instant(date, tz),
            kind: kind(),
            amount,
            category: optional(&category_input()),
            note: optional(&note_input()),
        });
    };

    rsx! {
        form { class: "form-card", onsubmit: submit,

            // --- Direction: segmented control rather than a <select>, so the
            // --- choice is visible without opening anything.
            div { class: "field",
                span { class: "field__label", "Type" }
                div { class: "segmented",
                    for option in TransactionKind::ALL {
                        button {
                            key: "{option.as_str()}",
                            r#type: "button",
                            class: if kind() == option { "segmented__item is-active" } else { "segmented__item" },
                            "data-kind": "{option.as_str()}",
                            onclick: move |_| kind.set(option),
                            "{option.label()}"
                        }
                    }
                }
            }

            div { class: "field",
                label { class: "field__label", r#for: "amount", "Amount" }
                input {
                    id: "amount",
                    class: "input",
                    r#type: "number",
                    // Two-decimal step and a positive minimum mirror the
                    // database CHECK constraint.
                    step: "0.01",
                    min: "0.01",
                    inputmode: "decimal",
                    placeholder: "0.00",
                    autofocus: true,
                    value: "{amount_input}",
                    oninput: move |event| amount_input.set(event.value()),
                }
            }

            div { class: "field",
                label { class: "field__label", r#for: "date", "Date" }
                input {
                    id: "date",
                    class: "input",
                    r#type: "date",
                    value: "{date_input}",
                    oninput: move |event| date_input.set(event.value()),
                }
            }

            div { class: "field",
                label { class: "field__label", r#for: "category", "Category" }
                input {
                    id: "category",
                    class: "input",
                    r#type: "text",
                    placeholder: "Groceries, Salary, Rent…",
                    value: "{category_input}",
                    oninput: move |event| category_input.set(event.value()),
                }
            }

            div { class: "field",
                label { class: "field__label", r#for: "note", "Note" }
                input {
                    id: "note",
                    class: "input",
                    r#type: "text",
                    placeholder: "Optional",
                    value: "{note_input}",
                    oninput: move |event| note_input.set(event.value()),
                }
            }

            if let Some(message) = error() {
                p { class: "field__error", role: "alert", "{message}" }
            }

            button {
                class: "btn btn--primary btn--block",
                r#type: "submit",
                disabled: submitting,
                if submitting { "Saving…" } else { "Save transaction" }
            }
        }
    }
}

/// Parse and validate the amount field.
///
/// Rejects zero and negatives: direction is carried by [`TransactionKind`], so a
/// signed amount here would be ambiguous rather than merely invalid.
fn parse_amount(raw: &str) -> Result<f64, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Enter an amount.".to_string());
    }

    match trimmed.parse::<f64>() {
        Ok(value) if value.is_finite() && value > 0.0 => Ok((value * 100.0).round() / 100.0),
        Ok(_) => Err("Amount must be greater than zero.".to_string()),
        Err(_) => Err("Amount must be a number.".to_string()),
    }
}

/// Treat a blank text field as absent rather than as an empty string, so the
/// column holds `NULL` instead of `''`.
fn optional(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// Combine the chosen date with the current wall-clock time, interpret it in the
/// user's timezone, and convert to UTC for storage.
///
/// Carrying the time-of-day (rather than pinning midnight) keeps same-day
/// entries in the order they were recorded.
fn to_utc_instant(date: NaiveDate, tz: FixedOffset) -> chrono::DateTime<Utc> {
    let now_local = Utc::now().with_timezone(&tz);
    let naive = date.and_time(now_local.time());

    tz.from_local_datetime(&naive)
        // A DST gap can make a local time nonexistent; falling back to "now"
        // is better than refusing the save.
        .single()
        .map(|dt| dt.with_timezone(&Utc))
        .unwrap_or_else(Utc::now)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_amounts() {
        assert!(parse_amount("").is_err());
        assert!(parse_amount("   ").is_err());
        assert!(parse_amount("abc").is_err());
        assert!(parse_amount("0").is_err());
        assert!(parse_amount("-5").is_err());
    }

    #[test]
    fn accepts_and_rounds_valid_amounts() {
        assert_eq!(parse_amount("10").unwrap(), 10.0);
        assert_eq!(parse_amount(" 249.75 ").unwrap(), 249.75);
        // Third decimal is rounded away to match numeric(14,2).
        assert_eq!(parse_amount("10.999").unwrap(), 11.0);
    }

    #[test]
    fn blank_text_becomes_none() {
        assert_eq!(optional("  "), None);
        assert_eq!(optional(" Rent "), Some("Rent".to_string()));
    }

    #[test]
    fn date_is_interpreted_in_the_users_timezone() {
        let bangkok = FixedOffset::east_opt(7 * 3600).unwrap();
        let date = NaiveDate::from_ymd_opt(2026, 7, 1).unwrap();

        let instant = to_utc_instant(date, bangkok);
        // Whatever the current time-of-day, the same instant must map back to
        // the date the user picked when viewed in their own timezone.
        assert_eq!(instant.with_timezone(&bangkok).date_naive(), date);
    }
}
