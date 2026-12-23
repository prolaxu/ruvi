//! The window app; `NOTES_DB` picks the database file.
//!
//! ```text
//! cargo run -p notes
//! ```

// No console window beside the app on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() -> Result<(), ruvi::Error> {
    notes::run()
}
