//! The app: its UI, from `ui/app.rui`. Your own Rust (files, network, a
//! database) goes in modules here; stores call it as `crate::...`.

pub mod ui {
    rui::include_ui!("app");
}
