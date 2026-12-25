//! Dialogs, menus and tooltips: who gets a click, a key and the focus.

use ruvi::testing::Screen;
use ruvi::NamedKey;

mod ui {
    ruvi::include_ui!("overlays");
}

fn screen() -> Screen<ui::UiState> {
    Screen::new(ui::UiState::new())
}

#[test]
fn a_dialog_closes_from_its_backdrop_only() {
    let mut s = screen();
    s.click("Open dialog");
    assert!(s.shows("Dialog title"));

    s.click("Dialog title");
    assert!(s.ui().page.dialog, "its own empty space does not close it");
    s.click("Save");
    assert_eq!(s.ui().page.saved, 1);
    assert!(s.ui().page.dialog);

    s.click_at(5.0, 700.0);
    assert!(!s.ui().page.dialog, "the backdrop does");
    assert_eq!(s.ui().page.under, 0, "and the page under it got nothing");
}

#[test]
fn a_dialog_works_on_a_scrolled_page() {
    let mut s = screen();
    s.click("Open from below");
    assert!(s.ui().page.dialog, "scrolled down to the button");
    s.click("Save");
    assert_eq!(s.ui().page.saved, 1, "fixed overlays don't scroll");
    assert_eq!(s.ui().page.under, 0);
}

#[test]
fn a_menu_closes_on_any_click_inside() {
    let mut s = screen();
    s.click("Menu");
    assert!(s.shows("Plain"));
    s.click("Plain");
    assert!(!s.ui().page.menu, "even on an item that does nothing");
    s.click("Menu");
    s.click("Count");
    assert_eq!((s.ui().page.saved, s.ui().page.menu), (1, false));
}

#[test]
fn a_select_works_in_a_dialog() {
    for open in ["Open dialog", "Open from below"] {
        let mut s = screen();
        s.click(open);
        s.click("Size");
        assert!(s.shows("Large"), "{open}: {:?}", s.texts());
        s.click("Large");
        assert_eq!(s.ui().page.picked, "l", "{open}");
        assert!(!s.shows("Small"), "{open}: the menu closed");
        assert!(s.ui().page.dialog, "{open}: the dialog did not");

        // Esc closes the menu first, then the dialog.
        s.click("Size");
        s.press(NamedKey::Escape);
        assert!(!s.shows("Small") && s.ui().page.dialog, "{open}");
        s.press(NamedKey::Escape);
        assert!(!s.ui().page.dialog, "{open}");
    }
}

#[test]
fn an_open_menu_goes_with_its_dialog() {
    let mut s = screen();
    s.click("Open dialog");
    s.click("Size");
    s.ui_mut().page.dialog = false;
    s.update();
    assert!(!s.shows("Large"), "{:?}", s.texts());
}

#[test]
fn a_button_that_is_gone_is_not_pressed_again() {
    let mut s = screen();
    s.click("Ask");
    s.press(NamedKey::Tab); // Cancel
    s.press(NamedKey::Tab); // Delete
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.deleted, 1);
    assert!(!s.shows("Sure?"));
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.deleted, 1, "it closed with its dialog");
}

#[test]
fn tab_stays_in_the_dialog() {
    let mut s = screen();
    s.click("Ask");
    for _ in 0..7 {
        s.press(NamedKey::Tab);
        assert!(s.shows("Sure?"));
    }
    s.press(NamedKey::Enter);
    let page = &s.ui().page;
    assert!(!page.ask, "one of the dialog's two buttons was pressed");
    assert!(!page.dialog && !page.menu, "not one under it");
}

#[test]
fn a_tooltip_shows_under_the_pointer() {
    let mut s = screen();
    assert!(!s.shows("A tooltip"));
    s.hover("Hint");
    assert!(s.shows("A tooltip"));
    s.hover("Menu");
    assert!(!s.shows("A tooltip"));
}

#[test]
fn an_overlay_goes_with_the_element_it_is_in() {
    let mut s = screen();
    assert!(
        !s.shows("Floating"),
        "v-if on a component that is an overlay"
    );
    s.ui_mut().page.fab = true;
    s.update();
    s.click("Floating");
    assert!(!s.shows("Floating"));
    s.ui_mut().page.inner = true;
    s.update();
    assert!(s.shows("Inner dialog"));
    s.ui_mut().page.here = false;
    s.update();
    assert!(!s.shows("Section") && !s.shows("Inner dialog"));
    s.click("Open dialog");
    assert!(s.ui().page.dialog, "and it no longer covers the page");
}

/// Skipped where there is no GPU to draw with, as on some CI machines.
#[test]
fn a_test_can_take_a_screenshot() {
    let mut s = screen();
    s.click("Menu");
    let path = std::env::temp_dir().join(format!("ruvi-shot-{}.png", std::process::id()));
    match s.screenshot(&ui::WINDOW, &path) {
        Err(ruvi::Error::NoAdapter) => return,
        r => r.expect("drawn"),
    }
    let png = std::fs::read(&path).expect("written");
    let _ = std::fs::remove_file(&path);
    assert_eq!(&png[1..4], b"PNG");
    let side = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().expect("four"));
    assert_eq!((side(16), side(20)), (1000, 800));
    s.click("Count");
    assert_eq!(s.ui().page.saved, 1, "and the test goes on");
}

#[test]
fn holds_up_under_stress() {
    crate::stress::stress(screen, |ui, n| {
        let page = &mut ui.page;
        let open = [
            &mut page.dialog,
            &mut page.menu,
            &mut page.ask,
            &mut page.inner,
        ];
        for (k, open) in open.into_iter().enumerate() {
            *open ^= n >> k & 1 == 1;
        }
    });
}
