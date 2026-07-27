//! Route-level screens.
//!
//! A view owns a screen's data flow: it calls `api`, holds submission state, and
//! navigates. Presentation is delegated to `crate::components`, so the split is
//! "what happens" here and "what it looks like" there.

mod add_transaction;
mod dashboard;
mod layout;
mod login;
mod not_found;
mod settings;

pub use add_transaction::AddTransaction;
pub use dashboard::Dashboard;
pub use layout::AppLayout;
pub use login::Login;
pub use not_found::NotFound;
pub use settings::Settings;
