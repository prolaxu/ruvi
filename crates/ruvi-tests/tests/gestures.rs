//! `@pan`, `@swipe`, `@hold` and `@click.repeat`, by finger and by mouse.

use ruvi::testing::Screen;
use ruvi::View;

mod ui {
    ruvi::include_ui!("gestures");
}

type Page = Screen<ui::UiState>;

fn screen() -> Page {
    Screen::with_size(ui::UiState::new(), 400.0, 800.0)
}

/// A point on the label `text`.
fn at(s: &Page, text: &str) -> (f32, f32) {
    let r = s.place_of(text).expect("shown");
    (r.x + 5.0, r.y + 5.0)
}

fn by((x, y): (f32, f32), dx: f32, dy: f32) -> (f32, f32) {
    (x + dx, y + dy)
}

fn log(s: &Page) -> Vec<&str> {
    s.ui().page.log.iter().map(String::as_str).collect()
}

#[test]
fn a_pan_has_a_start_moves_and_an_end() {
    for finger in [true, false] {
        let mut s = screen();
        let from = at(&s, "Free");
        match finger {
            true => s.swipe(from, by(from, 80.0, 16.0)),
            false => s.drag_at(from, by(from, 80.0, 16.0)),
        }
        assert_eq!(log(&s), ["start", "end", "swipe right"], "{finger}");
        // Without what told it apart from a click.
        let slop = if finger { 10.0 } else { 6.0 };
        assert_eq!((s.ui().page.x, s.ui().page.y), (80.0 - slop, 16.0));
        assert_eq!(s.ui().page.clicks, 0, "no click");
        s.click("Free");
        s.tap("Free");
        assert_eq!(s.ui().page.clicks, 2);
        assert_eq!(log(&s).len(), 3);
    }
}

#[test]
fn a_slow_drag_is_no_swipe() {
    let mut s = screen();
    let from = at(&s, "Free");
    s.hold(from, by(from, -60.0, 0.0));
    s.wait(0.5);
    s.let_go();
    assert_eq!(log(&s), ["start", "end"]);
    s.drag_at(from, by(from, 0.0, -20.0));
    assert_eq!(log(&s), ["start", "end", "start", "end"], "too short");
}

#[test]
fn only_the_ways_it_names() {
    let mut s = screen();
    let from = at(&s, "Ways");
    s.swipe(from, by(from, 60.0, 0.0));
    assert!(log(&s).is_empty());
    s.swipe(by(from, 90.0, 0.0), from);
    s.drag_at(from, by(from, 5.0, 60.0));
    assert_eq!(log(&s), ["to the left", "down"]);
    s.ui_mut().page.off = true;
    s.update();
    s.drag_at(from, by(from, 5.0, 60.0));
    assert_eq!(log(&s).len(), 2, "disabled");

    // It begins only that way, and doesn't go beyond where it began.
    let mut s = screen();
    let from = at(&s, "Down");
    s.drag_at(from, by(from, 0.0, -50.0));
    assert!(log(&s).is_empty());
    s.hold(from, by(from, 30.0, 50.0));
    assert_eq!((s.ui().page.x, s.ui().page.y), (0.0, 44.0));
    s.point_at(from.0, from.1 - 40.0);
    assert_eq!(s.ui().page.y, 0.0);
    s.leave();
    s.let_go();
    assert_eq!(log(&s), ["start", "end"], "also out of the window");
}

#[test]
fn holding_is_no_click() {
    let mut s = screen();
    let on = at(&s, "Hold");
    s.hold(on, on);
    s.wait(0.4);
    assert!(log(&s).is_empty(), "not yet");
    s.wait(0.2);
    assert_eq!(log(&s), ["held"]);
    s.wait(2.0);
    s.let_go();
    assert_eq!((log(&s).len(), s.ui().page.clicks), (1, 0));
    // Moving isn't holding.
    s.hold(on, by(on, 20.0, 0.0));
    s.wait(1.0);
    s.let_go();
    assert_eq!((log(&s).len(), s.ui().page.clicks), (1, 1));
}

#[test]
fn a_finger_that_holds_opens_a_menu_there() {
    let mut s = screen();
    let on = at(&s, "Menu");
    s.long_press("Menu");
    assert!(s.ui().page.menu, "and lifting it doesn't close it");
    let ids = s.ui().meta().box_ids;
    let menu = ids.iter().position(|b| *b == Some("menu")).expect("it");
    let [x, y, ..] = s.ui().boxes()[menu].rect;
    assert!(
        (x - on.0).abs() < 60.0 && (y - on.1).abs() < 30.0,
        "{x} {y}"
    );
}

#[test]
fn a_click_that_repeats() {
    let mut s = screen();
    s.click("More");
    s.tap("More");
    assert_eq!(s.ui().page.n, 2, "a click is one");
    let on = at(&s, "More");
    s.hold(on, on);
    assert_eq!(s.ui().page.n, 2);
    s.wait(0.5);
    for _ in 0..4 {
        s.wait(0.1);
    }
    assert_eq!(s.ui().page.n, 7);
    // Not while the pointer is elsewhere.
    s.point_at(390.0, 790.0);
    s.wait(1.0);
    s.wait(1.0);
    assert_eq!(s.ui().page.n, 7);
    s.point_at(on.0, on.1);
    s.wait(1.0);
    s.let_go();
    s.wait(1.0);
    assert_eq!(s.ui().page.n, 8, "and letting go is no other");
}

#[test]
fn it_stops_when_it_is_disabled() {
    let mut s = screen();
    let on = at(&s, "Till five");
    s.hold(on, on);
    for _ in 0..20 {
        s.wait(0.5);
    }
    s.let_go();
    assert_eq!(s.ui().page.n, 5);
}

#[test]
fn the_innermost_gesture_that_way_wins() {
    let mut s = screen();
    let on = at(&s, "Inner");
    s.drag_at(on, by(on, 60.0, 0.0));
    assert!(!log(&s).is_empty() && !log(&s).contains(&"outer"));
    s.ui_mut().page.log.clear();
    s.drag_at(by(on, 120.0, 0.0), by(on, 200.0, 0.0));
    assert_eq!(log(&s), ["outer"]);
}

#[test]
fn the_first_pixels_decide_between_a_gesture_and_scrolling() {
    let mut s = screen();
    let on = at(&s, "Row 2");
    let y = |s: &Page| s.place_of("Row 2").map(|r| r.y);
    // Up: the list scrolls, whatever comes after.
    let was = y(&s);
    s.swipe(on, by(on, 30.0, -40.0));
    assert!(y(&s) < was, "it scrolls");
    assert!(log(&s).is_empty());
    // Down again: it is no pan as long as the list has somewhere to go.
    s.settle();
    let on = at(&s, "Row 3");
    s.swipe(on, by(on, 0.0, 20.0));
    assert!(log(&s).is_empty(), "{:?}", log(&s));
    // Sideways: the row, and the list stays.
    s.settle();
    let on = at(&s, "Row 3");
    let was = y(&s);
    s.swipe(on, by(on, 60.0, 30.0));
    assert_eq!(log(&s), ["pan Row 3"]);
    assert_eq!(y(&s), was);
    assert_eq!(s.ui().page.clicks, 0);
}

#[test]
fn at_its_top_a_list_can_be_pulled() {
    let mut s = screen();
    let on = at(&s, "Row 1");
    s.swipe(on, by(on, 0.0, 80.0));
    assert_eq!(log(&s), ["start", "end"]);
    assert_eq!(s.ui().page.y, 70.0);
    // By mouse too, which doesn't scroll.
    s.drag_at(on, by(on, 0.0, 80.0));
    assert_eq!(log(&s).len(), 4);
}

#[test]
fn at_random() {
    for seed in 0..6 {
        screen().monkey(seed, 200);
    }
    screen().check();
}

#[test]
fn also_on_a_lifted_part_with_a_color() {
    let mut s = screen();
    let from = at(&s, "Lifted");
    s.swipe(from, by(from, 0.0, -60.0));
    assert!(log(&s).contains(&"under"));
}

#[test]
fn two_quick_clicks() {
    let mut s = screen();
    s.click("Bar");
    assert!(log(&s).is_empty());
    s.click("Bar");
    assert_eq!(log(&s), ["twice"]);
    s.click("Bar");
    assert_eq!(log(&s).len(), 1, "a third is the first of the next two");
    s.wait(1.0);
    s.click("Bar");
    s.wait(1.0);
    s.click("Bar");
    assert_eq!(log(&s).len(), 1, "too slow");
    // With a finger, too.
    s.wait(1.0);
    s.tap("Bar");
    s.tap("Bar");
    assert_eq!(log(&s).len(), 2);
    // A button in it has clicks of its own.
    s.click("In it");
    s.click("In it");
    assert_eq!((log(&s).len(), s.ui().page.clicks), (2, 2));
    s.click("Bar");
    s.click("In it");
    s.click("Bar");
    assert_eq!(log(&s).len(), 2);
}
