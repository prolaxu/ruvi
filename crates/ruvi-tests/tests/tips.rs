//! `<overlay hover>`: when a tooltip shows, and what takes it away.

use ruvi::testing::Screen;
use ruvi::NamedKey;

mod ui {
    ruvi::include_ui!("tips");
}

type Page = Screen<ui::UiState>;

fn screen() -> Page {
    Screen::with_size(ui::UiState::new(), 600.0, 500.0)
}

#[test]
fn it_waits_before_it_shows_and_before_it_goes() {
    let mut s = screen();
    s.hover("Save");
    assert!(s.shows("Ctrl+S"), "at once, without a delay");
    s.point_at(590.0, 490.0);
    assert!(!s.shows("Ctrl+S"));
    s.hover("Open");
    s.wait(0.4);
    assert!(!s.shows("Ctrl+O"));
    s.wait(0.2);
    assert!(s.shows("Ctrl+O"));
    // The next one doesn't wait again.
    s.hover("Print");
    assert!(s.shows("Ctrl+P"));
    s.point_at(590.0, 490.0);
    s.hover("Print");
    s.wait(0.4);
    s.point_at(590.0, 490.0);
    s.wait(1.0);
    assert!(!s.shows("Ctrl+P"), "gone before it was time");
    s.hover("Open");
    s.wait(0.6);
    s.point_at(590.0, 490.0);
    s.wait(0.1);
    assert!(s.shows("Ctrl+O"));
    s.wait(0.2);
    assert!(!s.shows("Ctrl+O"));
}

#[test]
fn it_shows_while_the_keyboard_is_there() {
    let mut s = screen();
    s.press(NamedKey::Tab);
    assert!(s.shows("Ctrl+S"));
    s.press(NamedKey::Tab);
    assert!(!s.shows("Ctrl+S"));
    s.press(NamedKey::Tab);
    s.wait(0.6);
    assert!(s.shows("Ctrl+P"));
    s.press(NamedKey::Escape);
    assert!(!s.shows("Ctrl+P"));
    // Enter is a click.
    let mut s = screen();
    s.press(NamedKey::Tab);
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.clicks, 1);
    assert!(!s.shows("Ctrl+S"));
    // Typing takes it away.
    for _ in 0..3 {
        s.press(NamedKey::Tab);
    }
    assert!(s.shows("Your name"), "{:?}", s.texts());
    s.type_text("a");
    assert!(!s.shows("Your name") && s.ui().page.text == "a");
}

#[test]
fn a_click_takes_it_away() {
    let mut s = screen();
    s.click("Save");
    assert!(!s.shows("Ctrl+S"));
    let r = s.place_of("Save").expect("shown");
    s.point_at(r.x + 9.0, r.y + 9.0);
    assert!(!s.shows("Ctrl+S"), "not until the pointer has left");
    s.point_at(590.0, 490.0);
    s.hover("Save");
    assert!(s.shows("Ctrl+S"));
    s.press(NamedKey::Escape);
    assert!(!s.shows("Ctrl+S"));
}

#[test]
fn scrolling_takes_it_away() {
    let mut s = screen();
    s.hover("Row 1");
    assert!(s.shows("About Row 1"));
    s.wheel(40.0);
    s.settle();
    assert!(
        !s.texts().iter().any(|t| t.starts_with("About")),
        "{:?}",
        s.texts()
    );
    let r = s.place_of("Row 3").expect("shown");
    s.point_at(r.x + 9.0, r.y + 9.0);
    assert!(s.shows("About Row 3"));
}

#[test]
fn a_finger_has_to_rest_on_it() {
    let mut s = screen();
    s.tap("Save");
    assert!(!s.shows("Ctrl+S"));
    assert_eq!(s.ui().page.clicks, 1);
    s.long_press("Save");
    assert!(s.shows("Ctrl+S"), "for a while after it is lifted");
    assert_eq!(s.ui().page.clicks, 1, "that is no click");
    s.wait(1.0);
    assert!(s.shows("Ctrl+S"));
    s.wait(1.0);
    assert!(!s.shows("Ctrl+S"));
    s.long_press("Open");
    assert!(s.shows("Ctrl+O"), "it has waited enough");
    s.tap("Row 0");
    assert!(!s.shows("Ctrl+O"));
    // The element's own use of it comes first.
    let r = s.place_of("Hold").expect("shown");
    s.long_press("Hold");
    s.hold((r.x, r.y), (r.x, r.y));
    s.wait(0.7);
    s.let_go();
    assert_eq!(s.ui().page.held, 1);
}

#[test]
fn at_random() {
    for seed in 0..6 {
        screen().monkey(seed, 200);
    }
    screen().check();
}
