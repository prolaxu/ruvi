//! Every ruvi:kit component. `ui/app.rui` is the window, `ui/pages/` has a page
//! per kind of component.

pub mod ui {
    ruvi::include_ui!("app");
}

/// Opens the app: `main` does, and Android.
pub fn run() -> Result<(), ruvi::Error> {
    ruvi::launch(ui::WINDOW, ui::UiState::new(), ())
}
ruvi::mobile!(run);
