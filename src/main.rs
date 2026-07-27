//! Personal Expense Tracker — binary entry point.
//!
//! This file does one thing: start the app. All composition lives in [`app::App`].
//! Keeping `main` this thin means the root component stays testable and the
//! wiring stays readable.

mod api;
mod app;
mod components;
mod logic;
mod models;
mod route;
mod state;
mod theme;
mod views;

fn main() {
    dioxus::logger::init(dioxus::logger::tracing::Level::INFO).expect("logger initializes");
    dioxus::launch(app::App);
}
