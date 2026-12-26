//! `@open`, `@closed` and a `timeout` that follows state, of `<overlay>`.

use ruvi::testing::Screen;
use ruvi::NamedKey;

mod ui {
    ruvi::include_ui!("turned");
}

fn screen() -> Screen<ui::UiState> {
    Screen::with_size(ui::UiState::new(), 800.0, 600.0)
}

fn said(s: &mut Screen<ui::UiState>) -> Vec<String> {
    std::mem::take(&mut s.ui_mut().page.said)
}

#[test]
fn says_that_it_opened_and_closed() {
    let mut s = screen();
    assert!(said(&mut s).is_empty(), "nothing is open yet");
    s.ui_mut().page.one = true;
    s.update();
    assert_eq!(said(&mut s), ["open one"]);
    s.update();
    assert!(said(&mut s).is_empty(), "once");
    s.press(NamedKey::Escape);
    assert_eq!(said(&mut s), ["closed one", "open two"]);
    assert!(s.shows("Two"), "what it did shows at once");
    // From state as well.
    s.ui_mut().page.two = false;
    s.update();
    assert_eq!(said(&mut s), ["closed two"]);
}

#[test]
fn in_the_rows_of_a_list() {
    let mut s = screen();
    s.click("B");
    assert_eq!(said(&mut s), ["open B"]);
    let rows = &mut s.ui_mut().page.rows;
    (rows[1].open, rows[2].open) = (false, true);
    s.update();
    assert_eq!(said(&mut s), ["closed B", "open C"]);
    // The row went away with it.
    s.ui_mut().page.rows.truncate(1);
    s.update();
    assert!(said(&mut s).is_empty());
    // Each row has its own time.
    s.ui_mut().page.rows[0].secs = 2.0;
    s.click("A");
    s.update();
    s.wait(1.0);
    assert!(s.shows("Row A"));
    s.wait(1.5);
    assert!(!s.shows("Row A"));
}

#[test]
fn a_time_from_state() {
    let mut s = screen();
    s.ui_mut().page.note = true;
    s.update();
    s.wait(2.0);
    s.ui_mut().page.again += 1;
    s.update();
    s.wait(2.0);
    assert!(s.shows("Note"), "it began again");
    s.ui_mut().page.secs = 0;
    s.update();
    s.wait(1000.0);
    assert!(s.shows("Note"), "for ever");
    s.ui_mut().page.secs = 4;
    s.update();
    s.wait(3.0);
    assert!(s.shows("Note"));
    s.wait(1.5);
    assert!(!s.shows("Note"));
    assert_eq!(said(&mut s), ["note", "no note"]);
    // What it is in went away.
    s.ui_mut().page.note = true;
    s.update();
    s.ui_mut().page.secs = -1;
    s.update();
    assert_eq!(said(&mut s), ["note", "no note"]);
}

#[test]
fn a_tooltip_too() {
    let mut s = screen();
    s.hover("Tip");
    assert_eq!(said(&mut s), ["tip"]);
    s.point_at(700.0, 500.0);
    s.update();
    assert_eq!(said(&mut s), ["no tip"]);
}

#[test]
fn a_sheet_at_the_top_goes_up() {
    let mut s = screen();
    let top = |s: &Screen<ui::UiState>| crate::drawn(s, "top").first().map(|r| r[1]);
    s.ui_mut().page.top = true;
    s.update();
    let at = top(&s).unwrap();
    // With the pointer, and back if it was only a little.
    s.hold((400.0, 100.0), (400.0, 60.0));
    s.update();
    let now = top(&s).unwrap();
    assert!(now < at - 25.0 && now > at - 41.0, "{at} {now}");
    s.wait(1.0);
    s.point_at(400.0, 90.0);
    s.let_go();
    s.wait(1.0);
    assert_eq!(top(&s), Some(at));
    assert_eq!(s.ui().page.asked, 0);
    // Not while it is busy.
    s.ui_mut().page.busy = true;
    s.update();
    s.swipe((400.0, 140.0), (400.0, 5.0));
    s.wait(1.0);
    assert_eq!((top(&s), s.ui().page.asked), (Some(at), 0));
    // One that the app keeps open comes back.
    s.ui_mut().page.busy = false;
    s.ui_mut().page.keep = true;
    s.update();
    s.swipe((400.0, 140.0), (400.0, 5.0));
    s.wait(1.0);
    s.wait(1.0);
    assert_eq!((top(&s), s.ui().page.asked), (Some(at), 1));
    s.ui_mut().page.keep = false;
    s.swipe((400.0, 140.0), (400.0, 5.0));
    s.wait(1.0);
    assert_eq!((s.ui().page.top, s.ui().page.asked), (false, 2));
}

#[test]
fn the_keyboard_comes_and_goes() {
    let mut s = screen();
    // A click is not the keyboard.
    s.click("Left");
    assert!(said(&mut s).is_empty());
    let mut s = screen();
    let mut all = Vec::new();
    for _ in 0..6 {
        s.press(NamedKey::Tab);
        all.push(said(&mut s).join(" "));
    }
    let heard: Vec<_> = all.iter().filter(|a| !a.is_empty()).collect();
    // The one around it hears of both, and nothing in between.
    assert_eq!(heard, ["in left", "not left", "out"]);
}
