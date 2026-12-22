//! The window app; `NOTES_DB` picks the database file.
//!
//! ```text
//! cargo run -p notes
//! ```

use notes::ui;

fn main() -> Result<(), rui::Error> {
    rui::launch(ui::WINDOW, ui::UiState::new(), ())
}
