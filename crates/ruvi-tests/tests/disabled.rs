//! `:disabled`, and overlays that are `passive`: toasts.

use ruvi::testing::Screen;
use ruvi::NamedKey;

mod ui {
    ruvi::include_ui!("disabled");
}

fn screen() -> Screen<ui::UiState> {
    Screen::new(ui::UiState::new())
}

#[test]
fn disabled_clicks_do_nothing() {
    let mut s = screen();
    s.click("Never");
    assert_eq!(s.ui().page.hits, 0);
    s.click("Maybe");
    assert_eq!(s.ui().page.hits, 1);
    s.ui_mut().page.off = true;
    s.update();
    s.click("Maybe");
    assert_eq!(s.ui().page.hits, 1);
    s.click("Always");
    assert_eq!(s.ui().page.hits, 2, "the same action elsewhere still runs");
}

#[test]
fn disabled_drags_do_nothing() {
    let mut s = screen();
    s.drag("Drag", 0.5);
    let at = s.ui().page.at;
    assert!(at > 0.4);
    s.ui_mut().page.off = true;
    s.update();
    s.drag("Drag", 0.9);
    assert_eq!(s.ui().page.at, at);
}

#[test]
fn disabled_per_row() {
    let mut s = screen();
    s.ui_mut().page.rows = [("free", false), ("locked", true)]
        .map(|(n, locked)| ui::Row {
            name: n.into(),
            locked,
        })
        .into();
    s.update();
    s.click("locked");
    assert_eq!(s.ui().page.hits, 0);
    s.click("free");
    assert_eq!(s.ui().page.hits, 10);
}

#[test]
fn a_toast_leaves_what_is_under_it_usable() {
    let mut s = screen();
    s.ui_mut().page.toast = true;
    s.update();
    s.click("Always");
    assert_eq!((s.ui().page.hits, s.ui().page.toast), (1, true));

    s.ui_mut().page.dialog = true;
    s.update();
    s.click("Toast");
    assert_eq!(s.ui().page.toast_hits, 1, "also over a dialog");
    assert!(s.ui().page.dialog);
    s.click("Always");
    assert_eq!(s.ui().page.hits, 1, "the dialog still covers the page");
    assert!(!s.ui().page.dialog && s.ui().page.toast);
    s.press(NamedKey::Escape);
    assert!(!s.ui().page.toast, "Esc runs its @close");
}

#[test]
fn holds_up_under_stress() {
    crate::stress::stress(screen, |_, _| {});
}
