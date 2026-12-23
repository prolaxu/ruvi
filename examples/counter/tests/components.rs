//! Each component on a test page of its own (`tests/ui/<component>.rui`),
//! clicked and read the way a user would.

use ruvi::testing::Screen;

mod confirm_button {
    ruvi::include_ui!("confirm-button");
}
mod stat {
    ruvi::include_ui!("stat");
}

#[test]
fn confirm_button_asks_before_it_acts() {
    let mut s = Screen::new(confirm_button::UiState::new());
    assert!(s.shows("Reset") && !s.shows("Sure?"), "{:?}", s.texts());

    s.click("Reset");
    assert!(s.shows("Sure?") && s.shows("No"));
    assert_eq!(s.ui().events.confirmed, 0, "asking does not confirm");

    s.click("No");
    assert!(s.shows("Reset") && !s.shows("Sure?"));
    assert_eq!(s.ui().events.confirmed, 0);

    s.click("Reset");
    s.click("Sure?");
    assert_eq!(s.ui().events.confirmed, 1, "@confirmed reached the parent");
    assert!(s.shows("Reset"), "and it is back to the start");
}

#[test]
fn each_confirm_button_has_its_own_state() {
    let mut s = Screen::new(confirm_button::UiState::new());
    s.click("Delete");
    assert!(s.shows("Really?"), "the ask prop: {:?}", s.texts());
    assert!(s.shows("Reset"), "the other one is not asking");
    s.click("Really?");
    assert_eq!(s.ui().events.confirmed, 0, "no handler on this one");
}

#[test]
fn stat_shows_its_label_and_value() {
    let s = Screen::new(stat::UiState::new());
    assert_eq!(s.texts(), ["Double", "10", "Step", "2.5"]);
}
