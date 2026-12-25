//! Fingers: taps, swipes, long presses and `@drag`.

use ruvi::testing::Screen;

mod ui {
    ruvi::include_ui!("touch");
}

fn screen() -> Screen<ui::UiState> {
    Screen::with_size(ui::UiState::new(), 400.0, 800.0)
}

fn top(s: &Screen<ui::UiState>, text: &str) -> f32 {
    s.place_of(text).expect("shown").y
}

#[test]
fn a_tap_is_a_click() {
    let mut s = screen();
    s.tap("Row 3");
    assert_eq!(s.ui().page.chosen, "Row 3");
    s.tap("Save");
    assert_eq!(s.ui().page.saved, 1);
}

#[test]
fn a_swipe_scrolls_what_is_there_and_clicks_nothing() {
    let mut s = screen();
    s.swipe((50.0, 250.0), (50.0, 90.0));
    assert_eq!(s.ui().page.chosen, "");
    s.click_at(50.0, 10.0);
    assert_eq!(s.ui().page.chosen, "Row 5", "160 px are 5 rows");
    // On the page, not on the list.
    let was = top(&s, "Tall");
    s.swipe((50.0, 700.0), (50.0, 600.0));
    assert!((was - top(&s, "Tall") - 100.0).abs() < 1.0);
    assert_eq!(s.ui().page.saved, 0);
}

#[test]
fn a_swipe_from_a_button_does_not_press_it() {
    let mut s = screen();
    let at = s.place_of("Plain").expect("shown");
    s.swipe((at.x + 5.0, at.y + 5.0), (at.x + 5.0, at.y - 60.0));
    assert_eq!(s.ui().page.saved, 0);
}

#[test]
fn a_small_move_is_still_a_tap() {
    let mut s = screen();
    let at = s.place_of("Plain").expect("shown");
    s.swipe((at.x + 5.0, at.y + 5.0), (at.x + 9.0, at.y + 8.0));
    assert_eq!(s.ui().page.saved, 10);
}

#[test]
fn a_long_press_is_a_right_click() {
    let mut s = screen();
    s.long_press("Save");
    assert!(s.ui().page.menu);
    assert_eq!(s.ui().page.saved, 0, "and no click");
    // Without a menu it stays a tap.
    s.long_press("Plain");
    assert_eq!(s.ui().page.saved, 10);
}

#[test]
fn a_slider_follows_the_finger() {
    let mut s = screen();
    let at = s.place_of("Level").expect("shown");
    let before = top(&s, "Tall");
    s.swipe((20.0, at.y + 5.0), (150.0, at.y - 60.0));
    assert!(
        (s.ui().page.level - 0.75).abs() < 0.01,
        "{}",
        s.ui().page.level
    );
    assert_eq!(top(&s, "Tall"), before, "the page stays");
}

#[test]
fn a_field_takes_the_keyboard_on_a_tap_only() {
    let mut s = screen();
    let at = s.place_of("Type here").expect("shown");
    s.swipe((at.x + 5.0, at.y + 5.0), (at.x + 5.0, at.y - 80.0));
    s.type_text("a");
    assert_eq!(s.ui().page.typed, "", "a swipe that begins there scrolls");
    s.tap("Type here");
    s.type_text("hi");
    assert_eq!(s.ui().page.typed, "hi");
}

#[test]
fn holds_up_under_stress() {
    let row = |n: usize| ui::Row {
        name: format!("Row {n}"),
    };
    crate::stress::stress(screen, |ui, n| {
        crate::stress::shuffle(&mut ui.page.rows, n, row)
    });
}

#[test]
fn a_drag_out_of_the_window_ends_where_it_left() {
    let mut s = screen();
    let at = s.place_of("Level").expect("shown");
    let y = at.y + 5.0;
    s.hold((at.x + 5.0, y), (at.x + 150.0, y));
    s.leave();
    s.let_go();
    assert_eq!(s.ui().page.level, 0.75);
}
