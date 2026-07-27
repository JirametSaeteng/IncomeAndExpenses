//! Domain types — data only.
//!
//! This layer is the base of the dependency graph: it depends on nothing else in
//! the crate, performs no I/O, and holds no UI state. Everything here is
//! `Clone + PartialEq` so it can cross a Dioxus component boundary as props.

mod session;
mod summary;
mod transaction;

pub use session::{Credentials, Session};
pub use summary::{DailySummary, GrandTotals};
pub use transaction::{NewTransaction, Transaction, TransactionKind};
