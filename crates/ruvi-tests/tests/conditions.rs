//! Statements behind a condition, and keys that go on when it doesn't hold.

use ruvi::testing::Screen;
use ruvi::NamedKey;

mod ui {
    ruvi::include_ui!("conditions");
}

fn page() -> Screen<ui::UiState> {
    let mut s = Screen::with_size(ui::UiState::new(), 400.0, 400.0);
    let cup = |name: &str| ui::Cup {
        name: name.into(),
        count: 0,
    };
    s.ui_mut().page.cups = vec![cup("red"), cup("blue")];
    s.update();
    s
}

#[test]
fn only_while_it_holds() {
    let mut s = page();
    for want in ["blue1", "blue2", "blue2"] {
        s.click("fill blue");
        // What comes after reads the item as it is now.
        assert_eq!(s.ui().page.said, want);
    }
    assert!(s.shows("blue has 2") && s.shows("red has 0"));
    s.click("closed");
    s.click("fill blue");
    assert!(s.shows("blue has 0"), "both conditions hold");
}

#[test]
fn a_key_goes_on_when_nothing_uses_it() {
    let mut s = page();
    s.click("closed");
    s.click("open");
    s.press(NamedKey::ArrowRight);
    assert!(s.shows("open") && s.shows("outer 0"), "used here");
    s.press(NamedKey::ArrowRight);
    assert!(s.shows("outer 1"), "nothing to do here: {:?}", s.texts());
    assert!(s.press(NamedKey::ArrowLeft));
    assert!(s.shows("closed"));
    assert!(!s.press(NamedKey::ArrowLeft), "neither condition holds");
}
