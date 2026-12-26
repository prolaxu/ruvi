//! The counter app, used the way a user would.

use counter::ui;
use ruvi::testing::Screen;

#[test]
fn dark_and_light() {
    let mut s = Screen::with_size(ui::UiState::new(), 420.0, 700.0);
    // It starts dark. Without a system to ask, auto is dark too.
    for (mode, next, dark) in [
        ("dark", "auto", true),
        ("auto", "light", false),
        ("light", "dark", true),
    ] {
        s.click(&format!("Theme: {mode}"));
        assert!(s.shows(&format!("Theme: {next}")));
        assert_eq!(ruvi::theme::is_dark(), dark);
        s.check();
    }
}

#[test]
fn clicks_update_the_ui() {
    let mut s = Screen::new(ui::UiState::new());
    assert!(s.shows("is even") && s.shows("Nothing yet. Press + or −."));
    assert!(!s.shows("Reset"), "hidden until something happens");
    s.check();

    s.click("+5");
    s.click("+");
    assert_eq!(s.ui().counter.count, 5);
    for want in ["5", "is odd", "10", "+ 5 → 5", "Reset"] {
        assert!(s.shows(want), "missing {want} in {:?}", s.texts());
    }
    assert!(!s.shows("Nothing yet. Press + or −."));

    // Reset asks first.
    s.click("Reset");
    s.check();
    assert_eq!(s.ui().counter.count, 5);
    s.click("Sure?");
    assert_eq!(s.ui().counter.count, 0);
    assert!(s.shows("is even") && !s.shows("Reset"), "{:?}", s.texts());
}
