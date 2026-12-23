//! The counter app, used the way a user would.

use counter::ui;
use ruvi::testing::Screen;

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
