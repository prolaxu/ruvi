//! More than one window.

use ruvi::testing::Screen;
use ruvi::{Control, NamedKey};

mod ui {
    ruvi::include_ui!("windows");
}

pub mod settings {
    ruvi::include_ui!("settings");
}

type Settings = Screen<settings::UiState>;

fn page() -> Screen<ui::UiState> {
    let mut s = Screen::with_size(ui::UiState::new(), 400.0, 400.0);
    s.ui_mut().main.name = "ada".into();
    s.update();
    s
}

#[test]
fn another_window_with_its_own_state() {
    let mut s = page();
    assert!(s.opened::<settings::UiState, ()>().is_none());
    s.click("settings");
    let mut w: Settings = s.opened().expect("it opened");
    assert!(w.shows("editing ada") && !s.exited());
    w.click("rename");
    assert!(w.shows("editing ada!") && s.shows("name: ada"));
    // What it sends comes to the store of the first.
    w.click("save");
    assert!(w.exited() && !s.exited());
    s.settle();
    assert!(s.shows("name: ada!"));
}

#[test]
fn only_one_while_it_is_open() {
    let mut s = page();
    s.click("look");
    assert!(s.shows("open: false"));
    s.click("settings");
    s.click("settings");
    assert!(s.shows("already open"));
    let mut w: Settings = s.opened().expect("it opened");
    assert!(s.opened::<settings::UiState, ()>().is_none(), "just one");
    s.click("look");
    assert!(s.shows("open: true"));
    w.close();
    s.click("look");
    assert!(s.shows("open: false"));
    // And again.
    s.click("settings");
    let mut w: Settings = s.opened().expect("a new one");
    s.click("shut");
    w.update();
    assert!(w.exited());
    s.click("quit");
    assert!(s.exited());
}

/// Closes its window with Escape, and keeps it open otherwise.
struct Stubborn;

impl ruvi::App<settings::UiState> for Stubborn {
    fn close(&mut self, _: &mut settings::UiState, ctl: &mut Control) {
        ctl.stay_open();
    }

    fn key(&mut self, _: &mut settings::UiState, key: ruvi::KeyPress<'_>, ctl: &mut Control) {
        if *key.key == ruvi::Key::Named(NamedKey::Escape) {
            ctl.close();
        }
    }
}

#[test]
fn an_app_of_its_own() {
    let mut s = page();
    let handle = ruvi::open_window(settings::WINDOW, settings::UiState::new(), Stubborn);
    s.update();
    assert!(s.opened::<settings::UiState, ()>().is_none(), "another app");
    let mut w = s
        .opened::<settings::UiState, Stubborn>()
        .expect("it opened");
    w.close();
    assert!(!w.exited() && handle.is_open());
    w.press(NamedKey::Escape);
    assert!(w.exited() && !handle.is_open());
}
