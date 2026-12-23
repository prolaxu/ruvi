//! Both windows, without a real one: `opened` has the second.

use ruvi::testing::Screen;
use two_windows::{settings, ui};

type Settings = Screen<settings::UiState>;

fn page() -> Screen<ui::UiState> {
    Screen::with_size(ui::UiState::new(), 520.0, 320.0)
}

#[test]
fn saving_changes_the_first_window() {
    let mut s = page();
    s.click("Settings");
    let mut w: Settings = s.opened().expect("the settings");
    assert_eq!(w.ui().form.name, "Ada");
    w.ui_mut().form.name = "Grace".into();
    w.update();
    w.click("Save");
    assert!(w.exited());
    s.settle();
    assert!(s.shows("Hello, Grace!"));
}

#[test]
fn cancelling_changes_nothing() {
    let mut s = page();
    s.click("Settings");
    let mut w: Settings = s.opened().expect("the settings");
    w.ui_mut().form.name = "Grace".into();
    w.update();
    w.click("Cancel");
    s.settle();
    assert!(w.exited() && s.shows("Hello, Ada!"));
}

#[test]
fn both_look_right() {
    let mut s = page();
    s.check();
    s.click("Settings");
    let mut w: Settings = s.opened().expect("the settings");
    w.check();
}
