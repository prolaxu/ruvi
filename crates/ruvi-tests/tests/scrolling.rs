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

#[test]
fn an_action_scrolls_a_row_into_view() {
    let mut s = screen();
    let act = |s: &mut Screen<ui::UiState>, f: fn(&mut ui::Log)| {
        f(&mut s.ui_mut().log);
        s.update();
    };
    act(&mut s, |log| log.show(3));
    assert_eq!(
        s.place_of("Row 0").map(|r| r.y > -1.0),
        Some(true),
        "it was in view"
    );
    act(&mut s, |log| log.show(3000));
    let at = s.place_of("Row 3000").expect("it is in view");
    assert!(at.y > 0.0 && at.y + 32.0 <= 300.0, "{at:?}");
    act(&mut s, |log| log.show(0));
    assert!(s.shows("Row 0"));
    act(&mut s, |log| log.add());
    let at = s
        .place_of("New")
        .expect("rows added by the same action count");
    assert!(at.y + 32.0 <= 301.0, "{at:?}");
    ruvi::reveal("nothing", 0.0, 0.0);
    s.update();
    assert!(s.shows("New"), "an unknown id does nothing");
}

#[test]
fn holds_up_under_stress() {
    let row = |n: usize| ui::Row {
        name: format!("New {n}"),
    };
    crate::stress::stress(screen, |ui, n| {
        crate::stress::shuffle(&mut ui.log.rows, n, row);
        if n % 5 == 0 {
            ui.log.show(n % 6000);
        }
    });
}
