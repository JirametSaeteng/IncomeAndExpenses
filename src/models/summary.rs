//! Aggregated, UI-facing shapes produced by `crate::logic`.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use super::transaction::Transaction;

/// One day's transactions, rolled up.
///
/// Produced exclusively by [`crate::logic::aggregate_by_date`]. The invariant
/// `net_balance == total_income - total_expense` holds by construction.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DailySummary {
    pub date: NaiveDate,
    pub total_income: f64,
    pub total_expense: f64,
    pub net_balance: f64,
    /// Number of raw transactions folded into this summary.
    pub transaction_count: usize,
    /// The underlying rows, newest-first, retained for drill-down UI.
    pub transactions: Vec<Transaction>,
}

impl DailySummary {
    /// `true` when the day ended in the black.
    pub fn is_positive(&self) -> bool {
        self.net_balance >= 0.0
    }
}

/// Totals across every summarized day. Rendered by the header strip.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct GrandTotals {
    pub total_income: f64,
    pub total_expense: f64,
    pub net_balance: f64,
    pub day_count: usize,
}

impl GrandTotals {
    pub fn is_positive(&self) -> bool {
        self.net_balance >= 0.0
    }
}
