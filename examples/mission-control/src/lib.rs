//! Mission Control: what rui can take. `ui/pages/` has the four pages, each
//! with its store in `ui/stores/`; `app` moves them on 60 times a second.

pub mod app;

pub mod ui {
    rui::include_ui!("app");
}
