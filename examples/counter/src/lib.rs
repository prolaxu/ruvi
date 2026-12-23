//! A counter, Pinia style: the store is plain Rust (`ui/stores/counter.rs`),
//! the page is `ui/app.rui`. Nothing here touches the UI: ruvi sees what the
//! actions changed and redraws just that.

pub mod ui {
    ruvi::include_ui!("app");
}

/// Opens the app: `main` does, and Android.
pub fn run() -> Result<(), ruvi::Error> {
    ruvi::launch(ui::WINDOW, ui::UiState::new(), ())
}
ruvi::mobile!(run);
