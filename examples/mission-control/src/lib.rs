//! Mission Control: what ruvi can take. `ui/pages/` has the four pages, each
//! with its store in `ui/stores/`; `app` moves them on 60 times a second.

pub mod app;

pub mod ui {
    ruvi::include_ui!("app");
}
