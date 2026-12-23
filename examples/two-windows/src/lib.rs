//! An app with two windows, each a `.rui` file with its own state. The first
//! opens the second with `rui::open_window`; what is saved there comes back
//! through a `rui::Background`.

pub mod ui {
    rui::include_ui!("app");
}

pub mod settings {
    rui::include_ui!("settings");
}
