//! The app: its UI, from `ui/app.rui`. Your own Rust (files, network, a
//! database) goes in modules here; stores call it as `crate::...`.

pub mod ui {
    ruvi::include_ui!("app");
}

/// Opens the app: `main` does, and Android.
pub fn run() -> Result<(), ruvi::Error> {
    ruvi::launch(ui::WINDOW, ui::UiState::new(), ())
}
ruvi::mobile!(run);
