//! Cross-cutting application state.
//!
//! Only genuinely global state belongs here. Anything scoped to one screen stays
//! a local `use_signal` inside that view.

mod session;
mod storage;
mod timezone;

pub use session::{provide_session, use_session};
pub use timezone::browser_offset;
