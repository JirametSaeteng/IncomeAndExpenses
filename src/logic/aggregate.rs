//! Raw rows → daily rollups. The domain core of the application.

use std::collections::BTreeMap;

use chrono::FixedOffset;

use crate::models::{DailySummary, GrandTotals, Transaction, TransactionKind};

/// Group transactions by calendar day and roll each group up into a
/// [`DailySummary`], returned **newest day first**.
///
/// `tz` is an explicit parameter, not ambient `Local` state. Timezone is the one
/// input that changes which card a late-evening transaction lands on, so it stays
/// visible at the call site — and lets these tests pin a fixed offset instead of
/// depending on the machine running them.
///
/// A `BTreeMap` does the grouping and the ordering in one pass: keys come out in
/// ascending date order, so a single `.rev()` yields descending without a sort.
pub fn aggregate_by_date(transactions: Vec<Transaction>, tz: FixedOffset) -> Vec<DailySummary> {
    let mut buckets: BTreeMap<_, Vec<Transaction>> = BTreeMap::new();

    for transaction in transactions {
        buckets
            .entry(transaction.day_in(tz))
            .or_default()
            .push(transaction);
    }

    buckets
        .into_iter()
        .rev()
        .map(|(date, mut rows)| {
            rows.sort_by(|a, b| b.occurred_at.cmp(&a.occurred_at));

            let mut total_income = 0.0;
            let mut total_expense = 0.0;

            for transaction in &rows {
                match transaction.kind {
                    TransactionKind::Income => total_income += transaction.amount,
                    TransactionKind::Expense => total_expense += transaction.amount,
                }
            }

            DailySummary {
                date,
                total_income,
                total_expense,
                net_balance: total_income - total_expense,
                transaction_count: rows.len(),
                transactions: rows,
            }
        })
        .collect()
}

/// Fold daily summaries into overall totals for the header strip.
pub fn grand_totals(summaries: &[DailySummary]) -> GrandTotals {
    summaries
        .iter()
        .fold(GrandTotals::default(), |mut acc, day| {
            acc.total_income += day.total_income;
            acc.total_expense += day.total_expense;
            acc.net_balance += day.net_balance;
            acc.day_count += 1;
            acc
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{DateTime, Utc};

    /// UTC+7 (Bangkok) — fixed so these tests do not depend on the host clock.
    fn bangkok() -> FixedOffset {
        FixedOffset::east_opt(7 * 3600).expect("valid offset")
    }

    fn utc() -> FixedOffset {
        FixedOffset::east_opt(0).expect("valid offset")
    }

    fn tx(id: &str, when: &str, kind: TransactionKind, amount: f64) -> Transaction {
        Transaction {
            id: id.to_string(),
            occurred_at: when.parse::<DateTime<Utc>>().expect("valid RFC 3339"),
            kind,
            amount,
            category: None,
            note: None,
        }
    }

    #[test]
    fn groups_by_day_and_sorts_newest_first() {
        let rows = vec![
            tx("a", "2026-07-01T08:00:00Z", TransactionKind::Income, 1000.0),
            tx("b", "2026-07-02T09:00:00Z", TransactionKind::Expense, 250.0),
            tx("c", "2026-07-01T13:00:00Z", TransactionKind::Expense, 400.0),
        ];

        let out = aggregate_by_date(rows, utc());

        assert_eq!(out.len(), 2);
        // Newest day first.
        assert_eq!(out[0].date.to_string(), "2026-07-02");
        assert_eq!(out[1].date.to_string(), "2026-07-01");

        let july_1 = &out[1];
        assert_eq!(july_1.total_income, 1000.0);
        assert_eq!(july_1.total_expense, 400.0);
        assert_eq!(july_1.net_balance, 600.0);
        assert_eq!(july_1.transaction_count, 2);
        // Within the day, newest first.
        assert_eq!(july_1.transactions[0].id, "c");
    }

    /// The behaviour that motivated making the offset explicit: 22:00 UTC on
    /// the 1st is already 05:00 on the 2nd in Bangkok, so the two timezones
    /// must bucket the same instant onto different cards.
    #[test]
    fn bucketing_follows_the_supplied_timezone() {
        let rows = vec![tx(
            "late",
            "2026-07-01T22:00:00Z",
            TransactionKind::Expense,
            120.0,
        )];

        let in_utc = aggregate_by_date(rows.clone(), utc());
        assert_eq!(in_utc[0].date.to_string(), "2026-07-01");

        let in_bangkok = aggregate_by_date(rows, bangkok());
        assert_eq!(in_bangkok[0].date.to_string(), "2026-07-02");
    }

    #[test]
    fn net_balance_invariant_holds() {
        let rows = vec![
            tx("a", "2026-07-01T08:00:00Z", TransactionKind::Income, 50.0),
            tx("b", "2026-07-01T09:00:00Z", TransactionKind::Expense, 75.5),
        ];

        let day = &aggregate_by_date(rows, utc())[0];
        assert_eq!(day.net_balance, day.total_income - day.total_expense);
        assert!(!day.is_positive());
    }

    #[test]
    fn empty_input_yields_empty_output() {
        assert!(aggregate_by_date(Vec::new(), utc()).is_empty());
        assert_eq!(grand_totals(&[]), GrandTotals::default());
    }

    #[test]
    fn grand_totals_sum_every_day() {
        let rows = vec![
            tx("a", "2026-07-01T08:00:00Z", TransactionKind::Income, 1000.0),
            tx("b", "2026-07-02T09:00:00Z", TransactionKind::Expense, 250.0),
        ];

        let totals = grand_totals(&aggregate_by_date(rows, utc()));
        assert_eq!(totals.day_count, 2);
        assert_eq!(totals.total_income, 1000.0);
        assert_eq!(totals.total_expense, 250.0);
        assert_eq!(totals.net_balance, 750.0);
        assert!(totals.is_positive());
    }
}
