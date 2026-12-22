//! `rui-dev`: runs a rui app while you work on it.
//!
//! - `runner`: builds the app, runs it, and runs it again after a change
//! - `socket`: talks to the running app, and keeps its state for the next run
//! - `check`: `rui-dev check`, which looks an app over without a window
//! - `edit`: changes classes in `.rui` files
//! - `rows`: turns what the app says into rows for the tools window
//! - `ui/`: the tools window itself, a rui app

pub mod check;
pub mod edit;
pub mod rows;
pub mod runner;
pub mod socket;

pub mod ui {
    rui::include_ui!("app");
}
