//! rs-process-manager: a Linux process manager.
//!
//! - `ui/`: what you see. `app.rui` lays out `components/`, which show `stores/`.
//! - `app`: what it does with clicks, keys and time.
//! - `view`: samples, as the stores want them.
//! - `monitor`, `sys`: samples, read from `/proc`.

pub mod app;
mod monitor;
mod sys;
mod view;

pub mod ui {
    ruvi::include_ui!("app");
}
