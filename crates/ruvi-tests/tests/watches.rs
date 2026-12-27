//! `@scroll`, `@resize`, `@visible` and scrolling from a store:
//! `ui/watches.rui`.

use crate::drawn;
use ruvi::testing::Screen;

mod ui {
    ruvi::include_ui!("watches");
}

fn screen() -> Screen<ui::UiState> {
    Screen::with_size(ui::UiState::new(), 600.0, 400.0)
}

fn scroll(s: &mut Screen<ui::UiState>, by: f32) {
    s.point_at(20.0, 200.0);
    s.wheel(by);
}

#[test]
fn scrolling_tells_where_and_which_way() {
    let mut s = screen();
    let p = &s.ui().page;
    assert_eq!((p.told, p.y, p.down), (1, 0.0, false), "how far it can go");
    assert_eq!((p.size, p.max), (400.0, 40.0 + 32_000.0 - 400.0));
    scroll(&mut s, 500.0);
    let p = &s.ui().page;
    assert_eq!((p.y, p.down, p.turn), (500.0, true, 0.0));
    assert_eq!((p.size, p.max), (400.0, 40.0 + 32_000.0 - 400.0));
    assert_eq!(p.inner, 500.0, "one in it hears it too");
    scroll(&mut s, -100.0);
    let p = &s.ui().page;
    assert_eq!((p.y, p.down, p.turn), (400.0, false, 500.0));
    let told = p.told;
    s.update();
    s.update();
    assert_eq!(s.ui().page.told, told, "and is quiet after");
    s.resize(600.0, 300.0);
    let p = &s.ui().page;
    assert_eq!((p.size, p.y, p.down), (300.0, 400.0, false), "less shows");
}

#[test]
fn a_store_scrolls() {
    let mut s = screen();
    s.click("to");
    assert_eq!(s.ui().page.y, 300.0);
    s.ui_mut().page.to();
    s.update();
    assert_eq!(s.ui().page.y, 300.0);
    s.click("top");
    assert_eq!(s.ui().page.y, 0.0, "the area around what was clicked");
}

#[test]
fn sizes_are_told_at_first_and_when_they_change() {
    let mut s = screen();
    let p = &s.ui().page;
    assert_eq!((p.w, p.h, p.sizes), (220.0, 40.0, 1));
    s.ui_mut().page.tall = true;
    s.update();
    assert_eq!((s.ui().page.h, s.ui().page.sizes), (80.0, 2));
    s.resize(800.0, 400.0);
    assert_eq!((s.ui().page.w, s.ui().page.sizes), (320.0, 3));
}

#[test]
fn a_handler_that_changes_the_layout_ends() {
    let mut s = screen();
    assert_eq!(s.ui().page.grow, 60.0, "until its condition is over");
    assert_eq!(drawn(&s, "grows").first().map(|b| b[3]), Some(60.0));
    // And one that never would.
    s.ui_mut().page.wild = true;
    s.update();
    let flips = s.ui().page.flips;
    assert!((2..200).contains(&flips), "{flips}");
}

#[test]
fn rows_come_into_view_and_leave() {
    let mut s = screen();
    let seen = |s: &Screen<ui::UiState>| {
        let mut all = s.ui().page.seen.clone();
        all.sort_unstable();
        all
    };
    assert_eq!(
        seen(&s),
        (0..12).collect::<Vec<_>>(),
        "360 pixels of 32 each"
    );
    assert!(!s.ui().page.end);
    scroll(&mut s, 3200.0);
    assert_eq!(
        seen(&s),
        (98..112).collect::<Vec<_>>(),
        "other rows in the same boxes; 8 pixels show of the first and the last"
    );
    scroll(&mut s, 1.0e6);
    assert!(s.ui().page.end, "the end, for loading more");
    assert_eq!(*seen(&s).last().unwrap(), 999);
    scroll(&mut s, -500.0);
    assert!(!s.ui().page.end);
}

#[test]
fn the_pointer_comes_and_goes() {
    let mut s = screen();
    let [x, y, ..] = drawn(&s, "over")[0];
    let told = |s: &Screen<ui::UiState>| (s.ui().page.on, s.ui().page.left);
    assert_eq!(told(&s), (0, 0));
    s.point_at(x + 100.0, y + 30.0);
    assert_eq!(told(&s), (1, 0));
    s.point_at(x + 5.0, y + 5.0);
    assert_eq!(told(&s), (1, 0), "what is in it is part of it");
    s.point_at(x + 100.0, y + 60.0);
    assert_eq!(told(&s), (1, 1));
    s.point_at(x + 100.0, y + 30.0);
    s.leave();
    assert_eq!(told(&s), (2, 2), "out of the window");
    s.point_at(20.0, 40.0 + 32.0 * 3.0 + 5.0);
    assert_eq!(s.ui().page.row_on, 3, "a row of a list");
    // A finger doesn't point.
    let to = (x + 100.0, y + 30.0);
    s.swipe(to, to);
    assert_eq!(told(&s), (2, 2));
}

#[test]
fn it_has_no_issues() {
    screen().check();
    for seed in 0..4 {
        screen().monkey(seed, 200);
    }
}

mod turned {
    ruvi::include_ui!("wheel");
}

#[test]
fn the_wheel_goes_to_the_innermost_that_wants_it() {
    let mut s = Screen::with_size(turned::UiState::new(), 400.0, 400.0);
    s.check();
    let mid = |s: &Screen<turned::UiState>, id: &str| {
        let [x, y, w, h] = crate::place(s, id);
        (x + w / 2.0, y + h / 2.0)
    };
    let below = |s: &Screen<turned::UiState>| s.place_of("Below").unwrap().y;
    let (map, list, field, top) = (mid(&s, "map"), mid(&s, "list"), mid(&s, "field"), below(&s));
    // The map has no use for it now, so what is around it gets it.
    s.point_at(map.0, map.1);
    s.wheel(30.0);
    let p = &s.ui().page;
    assert_eq!((p.zoom, p.outer), (1.0, 30.0));
    s.ui_mut().page.zooms = true;
    s.update();
    s.wheel(30.0);
    s.wheel_sideways(-5.0);
    let p = &s.ui().page;
    assert_eq!((p.zoom, p.across, p.outer), (31.0, -5.0, 30.0));
    // A disabled one never does.
    s.ui_mut().page.shut = true;
    s.update();
    s.wheel(30.0);
    assert_eq!((s.ui().page.zoom, s.ui().page.outer), (31.0, 60.0));
    // A list in it scrolls first, and once it is at its end the others get it.
    s.point_at(list.0, list.1);
    s.wheel(500.0);
    assert_eq!(s.ui().page.outer, 60.0);
    s.settle();
    s.wheel(10.0);
    assert_eq!(s.ui().page.outer, 70.0);
    // Only with the keyboard.
    s.point_at(field.0, field.1);
    s.wheel(10.0);
    assert_eq!((s.ui().page.held, s.ui().page.outer), (0.0, 80.0));
    s.click("Click me");
    s.wheel(10.0);
    assert_eq!((s.ui().page.held, s.ui().page.outer), (10.0, 80.0));
    assert_eq!(below(&s), top, "and the page stays all the time");
    s.point_at(200.0, 390.0);
    s.wheel(30.0);
    s.settle();
    assert_eq!(below(&s), top - 30.0);
}

#[test]
fn a_timer_runs_while_it_can_be_seen() {
    let mut s = screen();
    s.ui_mut().page.every = 2.0;
    s.update();
    s.wait(1.5);
    assert_eq!(s.ui().page.times, 0);
    s.wait(0.75);
    let p = &s.ui().page;
    assert_eq!((p.times, p.passed, p.still), (1, 2.25, true));
    // And again. One of them for all the time nobody looked.
    s.wait(7.0);
    assert_eq!(s.ui().page.times, 2);
    // It starts over with another key.
    s.wait(1.5);
    s.ui_mut().page.of = "b".into();
    s.update();
    s.wait(1.5);
    assert_eq!(s.ui().page.times, 2);
    s.with_motion();
    s.wait(0.6);
    assert_eq!((s.ui().page.times, s.ui().page.still), (3, false));
    s.ui_mut().page.every = 0.0;
    s.update();
    s.wait(9.0);
    assert_eq!(s.ui().page.times, 3);
}

#[test]
fn the_keyboard_comes_and_goes() {
    let mut s = screen();
    assert!(!s.ui().page.keys);
    for _ in 0..20 {
        s.press(ruvi::NamedKey::Tab);
        if s.ui().page.keys {
            break;
        }
    }
    assert!(s.ui().page.keys);
    s.press(ruvi::NamedKey::Tab);
    assert!(!s.ui().page.keys);
}
