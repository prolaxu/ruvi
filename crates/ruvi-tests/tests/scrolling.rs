//! The page, `<scroll>` areas and virtual lists: what is under the pointer
//! after things moved.

use ruvi::testing::Screen;
use ruvi::NamedKey;

mod ui {
    ruvi::include_ui!("scrolling");
}

fn screen() -> Screen<ui::UiState> {
    Screen::new(ui::UiState::new())
}

#[test]
fn the_wheel_scrolls_the_area_under_the_pointer() {
    let mut s = screen();
    s.click_at(10.0, 10.0);
    assert_eq!(s.ui().log.chosen, "Row 0");
    s.wheel(3200.0);
    s.click_at(10.0, 10.0);
    assert_eq!(s.ui().log.chosen, "Row 100", "rows follow the scrolling");
    assert!(!s.shows("Row 0"), "far rows are not laid out");
}

#[test]
fn the_wheel_scrolls_the_page_elsewhere() {
    let mut s = screen();
    s.point_at(10.0, 600.0);
    s.wheel(200.0);
    // The area is 200 up: its 4th hundred of pixels is now at the top.
    s.click_at(10.0, 10.0);
    assert_eq!(s.ui().log.chosen, "Row 6");
}

#[test]
fn an_area_only_takes_clicks_where_it_shows() {
    let mut s = screen();
    s.click_at(10.0, 320.0);
    assert_eq!(s.ui().log.chosen, "", "rows past its edge are cut off");
}

#[test]
fn page_keys_and_clicks_below_the_fold() {
    let mut s = screen();
    s.press(NamedKey::End);
    s.click_at(10.0, 790.0);
    assert_eq!(s.ui().log.last, 1, "the last box is at the bottom");
    s.press(NamedKey::Home);
    s.click("Last");
    assert_eq!(s.ui().log.last, 2, "click() scrolls to it");
}
