//! The browser's current UTC offset.
//!
//! This is ambient environment, which is exactly why it lives here and not in
//! `crate::logic`: the aggregation takes the offset as a parameter so it stays
//! pure and testable, and this is the one place that reads it from the platform.

use chrono::{FixedOffset, Local, Offset};

/// The user's current UTC offset, as reported by the browser.
///
/// Read once per render of the screen that needs it. Note this is a *fixed*
/// offset sampled now, not a full timezone: a session spanning a DST boundary
/// will not re-bucket historical days until reload. That is an acceptable
/// trade for keeping the aggregation pure.
pub fn browser_offset() -> FixedOffset {
    Local::now().offset().fix()
}
