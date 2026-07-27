//! Reusable presentation components.
//!
//! Components in this layer render props and raise events. They do not fetch,
//! do not route, and do not read global state unless it is genuinely ambient
//! (the session, in `AppHeader`). Screens compose them — see `crate::views`.

mod app_header;
mod daily_card;
mod states;
mod totals_strip;
mod transaction_form;
mod transaction_row;

pub use app_header::AppHeader;
pub use daily_card::DailySummaryCard;
pub use states::{EmptyState, ErrorState, LoadingState, SetupState};
pub use totals_strip::TotalsStrip;
pub use transaction_form::TransactionForm;
