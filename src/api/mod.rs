//! Network layer — the only part of the crate that performs I/O.
//!
//! Nothing above this layer constructs a URL or a header. Views and components
//! call `api::auth::*` / `api::transactions::*` and receive domain types or a
//! typed [`ApiError`].

pub mod auth;
pub mod client;
pub mod error;
pub mod settings;
pub mod transactions;

pub use client::is_configured;
pub use error::ApiError;
