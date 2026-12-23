//! A client for SQLite and MySQL databases. `ui/` is what you see, with its
//! state in `ui/stores/client.rs`; the rest knows nothing of the UI:
//!
//! - `db`: the databases, behind one interface
//! - `page`: a tab, with the edits not saved yet
//! - `sql`: colors, statements and completion for the editor
//! - `export`: rows as CSV, JSON and more
//! - `saved`: connections and history between runs
//! - `sample`: a small database to try it with

pub mod db;
pub mod export;
pub mod page;
pub mod sample;
pub mod saved;
pub mod sql;

pub mod ui {
    ruvi::include_ui!("app");
}

/// Keeps the window open while there are edits to ask about.
pub struct App;

impl ruvi::App<ui::UiState> for App {
    fn close(&mut self, ui: &mut ui::UiState, ctl: &mut ruvi::Control) {
        if ui.client.asks_to_quit() {
            ctl.stay_open();
        }
    }
}
