//! A counter, Pinia style: the store is plain Rust (`ui/stores/counter.rs`),
//! the page is `ui/app.rui`. Nothing here touches the UI: rui sees what the
//! actions changed and redraws just that.

pub mod ui {
    rui::include_ui!("app");
}

/// Opens the app: `main` does, and Android.
pub fn run() -> Result<(), rui::Error> {
    rui::launch(ui::WINDOW, ui::UiState::new(), ())
}
rui::mobile!(run);
