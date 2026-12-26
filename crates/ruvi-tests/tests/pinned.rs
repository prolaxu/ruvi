//! `sticky left-0` and `sticky top-0` in areas in each other, and the room for
//! the bar of a `<scroll sideways>`: `ui/pinned.rui`.

use crate::{drawn, place};
use ruvi::testing::Screen;
use ruvi::{Key, ModifiersState, NamedKey};

const SHIFT: ModifiersState = ModifiersState::SHIFT;

mod ui {
    ruvi::include_ui!("pinned");
}

fn screen() -> Screen<ui::UiState> {
    Screen::with_size(ui::UiState::new(), 400.0, 300.0)
}

#[test]
fn a_column_stays_at_the_left() {
    let mut s = screen();
    s.point_at(200.0, 250.0);
    s.wheel_sideways(150.0);
    assert_eq!(drawn(&s, "name")[2][0], 0.0);
    assert_eq!(drawn(&s, "near")[2][0], 80.0 - 150.0);
    assert_eq!(drawn(&s, "corner")[0][0], 0.0);
    assert_eq!(drawn(&s, "second")[0][0], 80.0, "as far as state says");
    s.ui_mut().page.far = 120.0;
    s.update();
    assert_eq!(drawn(&s, "second")[0][0], 120.0);
    s.check();
}

#[test]
fn a_head_stays_at_the_top_through_a_sideways_area() {
    let mut s = screen();
    s.point_at(200.0, 250.0);
    s.wheel_sideways(150.0);
    assert_eq!(drawn(&s, "head")[0][1], 100.0);
    s.wheel(300.0);
    assert_eq!(drawn(&s, "head")[0][1], 0.0);
    assert_eq!(
        drawn(&s, "corner")[0][..2],
        [0.0, 0.0],
        "in both directions"
    );
    assert_eq!(drawn(&s, "name")[10][1], 100.0 + 40.0 + 400.0 - 300.0);
    s.wheel(2000.0);
    assert!(drawn(&s, "head")[0][1] < -40.0, "it leaves with its table");
}

#[test]
fn what_is_pinned_takes_the_click() {
    let mut s = screen();
    s.point_at(200.0, 250.0);
    s.wheel_sideways(80.0);
    s.click_at(40.0, 160.0);
    assert_eq!(s.ui().page.clicked, "", "the name is over the button");
    s.wheel_sideways(-80.0);
    s.click_at(120.0, 160.0);
    assert_eq!(s.ui().page.clicked, "line 0");
}

#[test]
fn the_focus_is_not_under_what_is_pinned() {
    let mut s = screen();
    // To the far end, and back.
    for _ in 0..20 {
        s.press(NamedKey::Tab);
    }
    let far = drawn(&s, "last")[9];
    assert!(far[0] + far[2] <= 400.0, "{far:?}");
    s.press_with(SHIFT, Key::Named(NamedKey::Tab));
    let near = drawn(&s, "near")[9];
    assert!(near[0] >= 80.0, "right of the name: {near:?}");
    for _ in 0..12 {
        s.press_with(SHIFT, Key::Named(NamedKey::Tab));
    }
    let near = drawn(&s, "near")[3];
    assert!(near[1] >= 40.0, "below the head: {near:?}");
}

#[test]
fn the_bar_has_room_below_what_is_wider() {
    let mut s = screen();
    let high = |s: &Screen<ui::UiState>| place(s, "below")[1] - place(s, "wide")[1];
    assert_eq!(high(&s), 21.0 * 40.0 + 10.0);
    s.ui_mut().page.narrow = true;
    s.update();
    assert_eq!(high(&s), 21.0 * 40.0, "without a bar it needs none");
}
