// No console window beside the app on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use two_windows::ui;

fn main() -> Result<(), ruvi::Error> {
    ruvi::launch(ui::WINDOW, ui::UiState::new(), ())
}
