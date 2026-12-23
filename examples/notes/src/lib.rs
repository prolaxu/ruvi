//! A notes app on SQLite. `ui/` is what you see, with its state in
//! `ui/stores/notes.rs`; `db` keeps the notes, and knows nothing of the UI.

pub mod db;

pub mod ui {
    rui::include_ui!("app");
}

/// Opens the app: `main` does, and Android.
pub fn run() -> Result<(), rui::Error> {
    rui::launch(ui::WINDOW, ui::UiState::new(), ())
}
rui::mobile!(run);
