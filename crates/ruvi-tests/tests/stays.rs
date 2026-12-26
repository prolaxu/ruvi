//! `sticky`, `fixed`, `z-10`, `translate-x-2` and `scale-110`:
//! `ui/stays.rui`.

use crate::{close, drawn, place};
use ruvi::testing::Screen;
use ruvi::NamedKey;

mod ui {
    ruvi::include_ui!("stays");
}

fn screen() -> Screen<ui::UiState> {
    Screen::with_size(ui::UiState::new(), 600.0, 400.0)
}

fn scroll(s: &mut Screen<ui::UiState>, by: f32) {
    s.point_at(300.0, 200.0);
    s.wheel(by);
}

#[test]
fn sticky_heads_push_each_other_out() {
    let mut s = screen();
    let y =
        |s: &Screen<ui::UiState>| -> Vec<f32> { drawn(s, "head").iter().map(|r| r[1]).collect() };
    assert_eq!(y(&s), [0.0, 300.0, 600.0]);
    scroll(&mut s, 100.0);
    assert_eq!(y(&s), [0.0, 200.0, 500.0], "the first stays");
    scroll(&mut s, 180.0);
    assert_eq!(y(&s), [-20.0, 20.0, 320.0], "it leaves with its part");
    scroll(&mut s, 60.0);
    assert_eq!(y(&s)[1], 0.0);
}

#[test]
fn sticky_at_the_bottom() {
    let mut s = screen();
    assert_eq!(drawn(&s, "foot")[0][1], 400.0 - 32.0);
    scroll(&mut s, 5000.0);
    assert_eq!(drawn(&s, "foot")[0][1], 400.0 - 32.0, "where it belongs");
}

#[test]
fn what_is_stuck_covers_what_goes_under_it() {
    let mut s = screen();
    // "item A" is 40 to 80 down: under the head now.
    scroll(&mut s, 40.0);
    s.click_at(200.0, 20.0);
    assert_eq!(s.ui().page.under, 0, "the head takes the click");
    s.click_at(200.0, 60.0);
    assert_eq!(s.ui().page.under, 0, "there is nothing now");
    scroll(&mut s, -40.0);
    s.click_at(200.0, 60.0);
    assert_eq!(s.ui().page.under, 1);
}

#[test]
fn fixed_keeps_its_place_in_the_area() {
    let mut s = screen();
    let at = [320.0 - 16.0 - 40.0, 400.0 - 16.0 - 40.0, 40.0, 40.0];
    assert_eq!(drawn(&s, "corner"), [at]);
    scroll(&mut s, 333.0);
    assert_eq!(drawn(&s, "corner"), [at]);
    s.click("go");
    assert_eq!(s.ui().page.over, 1);
    s.resize(600.0, 300.0);
    assert_eq!(drawn(&s, "corner")[0][1], 300.0 - 56.0);
    // Without an area, in the window.
    assert_eq!(drawn(&s, "pin"), [[560.0, 260.0, 40.0, 40.0]]);
}

#[test]
fn a_menu_opens_at_what_is_fixed() {
    let mut s = screen();
    s.click("pin");
    let menu = drawn(&s, "menu")[0];
    assert!(
        menu[1] + menu[3] <= 361.0 && menu[1] > 200.0,
        "over it: {menu:?}"
    );
    assert!(menu[0] + menu[2] <= 600.0, "in the window: {menu:?}");
}

#[test]
fn more_z_is_over_less() {
    let mut s = screen();
    // Both are at 370, 50; "low" comes first in the file.
    s.click_at(320.0 + 60.0, 60.0);
    assert_eq!((s.ui().page.over, s.ui().page.under), (1, 0));
    s.click_at(320.0 + 100.0, 100.0);
    assert_eq!(s.ui().page.under, 1);
}

#[test]
fn moved_and_bigger() {
    let mut s = screen();
    let (moved, big) = (place(&s, "moved"), place(&s, "big"));
    s.ui_mut().page.away = true;
    s.update();
    let [x, y, w, h] = drawn(&s, "moved")[0];
    assert_eq!([x, y, w, h], [moved[0] + 40.0, moved[1] - 20.0, 80.0, 80.0]);
    assert_eq!(place(&s, "moved"), moved, "the layout stays");
    let [x, y, w, h] = drawn(&s, "big")[0];
    assert_eq!([x, y, w, h], [big[0] - 20.0, big[1] - 20.0, 80.0, 80.0]);
    assert!(close(
        s.labels().iter().find(|t| t.text == "big").unwrap().scale,
        2.0
    ));
    // Clicks go where it is drawn.
    s.click_at(moved[0] + 10.0, moved[1] + 40.0);
    assert_eq!(s.ui().page.under, 0);
    s.click_at(moved[0] + 110.0, moved[1] + 10.0);
    assert_eq!(s.ui().page.under, 1);
}

#[test]
fn the_keyboard_does_not_scroll_to_what_stays() {
    let mut s = screen();
    scroll(&mut s, 50.0);
    for _ in 0..12 {
        s.press(NamedKey::Tab);
        assert!(drawn(&s, "corner")[0][1] == 344.0);
    }
}

#[test]
fn it_has_no_issues() {
    // It is made for a window of one size.
    let mut all = screen().issues();
    all.retain(|i| i.kind != "off-window");
    assert!(all.is_empty(), "{all:?}");
    for seed in 0..4 {
        screen().monkey(seed, 200);
    }
}
