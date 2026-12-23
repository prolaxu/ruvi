//! Every rui:kit component. `ui/app.rui` is the window, `ui/pages/` has a page
//! per kind of component.

pub mod ui {
    rui::include_ui!("app");
}

/// Opens the app: `main` does, and Android.
pub fn run() -> Result<(), rui::Error> {
    rui::launch(ui::WINDOW, ui::UiState::new(), ())
}
rui::mobile!(run);
