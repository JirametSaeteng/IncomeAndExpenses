//! Pure data transformation.
//!
//! Everything in this layer is deterministic and side-effect free — no I/O, no
//! signals, no `web_sys`, no ambient clock or timezone. That is precisely what
//! makes it testable with plain `cargo test` on the host toolchain, with no
//! browser and no network. Keep it that way.

mod aggregate;
mod format;
mod username;

pub use aggregate::{aggregate_by_date, grand_totals};
pub use format::{format_amount, format_signed};
// `UsernameError` is intentionally not re-exported: no caller matches on it
// yet, they only display it. Re-export it here the moment one needs to.
pub use username::{from_email, normalize, to_email};
