//! An app with two windows, each a `.rui` file with its own state. The first
//! opens the second with `ruvi::open_window`; what is saved there comes back
//! through a `ruvi::Background`.

pub mod ui {
    ruvi::include_ui!("app");
}

pub mod settings {
    ruvi::include_ui!("settings");
}
