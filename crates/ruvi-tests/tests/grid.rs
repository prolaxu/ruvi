//! Rows of cells in a virtual list, scrolling sideways, and a text box for
//! code: `ui/grid.rui`.

use ruvi::testing::Screen;
use ruvi::{Key, ModifiersState, NamedKey, Sel, View};
use std::ops::Range;

mod ui {
    ruvi::include_ui!("grid");
}

pub fn colors(text: &str) -> Vec<(Range<usize>, ruvi::Color)> {
    let at = text.find("select");
    at.map(|i| (i..i + 6, [1.0, 0.0, 0.0, 1.0]))
        .into_iter()
        .collect()
}

fn table(columns: usize, rows: usize) -> Screen<ui::UiState> {
    let mut view = ui::UiState::new();
    view.grid.fill(columns, rows);
    Screen::new(view)
}

fn code() -> Screen<ui::UiState> {
    let mut s = table(1, 1);
    s.ui_mut().focus(Some("code.text"));
    s.update();
    s
}

fn ctrl(s: &mut Screen<ui::UiState>, c: &str) {
    s.press_with(ModifiersState::CONTROL, Key::Character(c.into()));
}

#[test]
fn a_long_list_has_cells() {
    let mut s = table(5, 50_000);
    assert!(s.shows("0:0") && s.shows("3:4") && !s.shows("3:5"));
    s.click("4:2");
    assert_eq!(s.ui().grid.picked, "4:2");
    s.point_at(100.0, 150.0);
    s.wheel(32.0 * 40_000.0);
    assert!(s.shows("40003:1"), "{:?}", s.texts());
    assert!(!s.shows("3:1"));
    s.click("40003:3");
    assert_eq!(s.ui().grid.picked, "40003:3");
    // One cell changes, far down.
    s.ui_mut().grid.rows[40_003].cells[1].text = "new".into();
    s.update();
    assert!(s.shows("new") && !s.shows("40003:1"));
    s.click("new");
    assert_eq!(s.ui().grid.picked, "new");
}

#[test]
fn another_result_replaces_the_cells() {
    let mut s = table(12, 1000);
    s.point_at(100.0, 150.0);
    s.wheel(32.0 * 500.0);
    s.ui_mut().grid.fill(2, 3);
    s.update();
    s.update();
    assert!(s.shows("2:1") && s.shows("col 1"), "{:?}", s.texts());
    assert!(!s.shows("2:2") && !s.shows("col 2") && !s.shows("3:0"));
    s.ui_mut().grid.fill(12, 9);
    s.update();
    assert!(s.shows("8:3"), "{:?}", s.texts());
}

#[test]
fn scrolls_both_ways() {
    let mut s = table(20, 100);
    let x = |s: &Screen<ui::UiState>, t: &str| s.place_of(t).map(|r| (r.x, r.y));
    let (head, cell) = (x(&s, "col 8"), x(&s, "2:8"));
    assert_eq!(head.map(|p| p.0), cell.map(|p| p.0), "lined up");
    s.point_at(100.0, 150.0);
    s.wheel_sideways(150.0);
    s.wheel(64.0);
    let (head2, cell2) = (x(&s, "col 8"), x(&s, "2:8"));
    let moved = |a: Option<(f32, f32)>, b: Option<(f32, f32)>| {
        let (a, b) = (a.expect("shown"), b.expect("shown"));
        (b.0 - a.0, b.1 - a.1)
    };
    assert_eq!(
        moved(head, head2),
        (-150.0, 0.0),
        "the head only goes sideways"
    );
    assert_eq!(moved(cell, cell2), (-150.0, -64.0));
    // What is under the pointer is what gets the click.
    s.click_at(60.0, 32.0 + 16.0);
    assert_eq!(s.ui().grid.picked, "2:2");
    // As far as the last column, and no further.
    s.wheel_sideways(99_999.0);
    s.click_at(990.0, 32.0 + 16.0);
    assert_eq!(s.ui().grid.picked, "2:19");
    s.click("2:0");
    assert_eq!(s.ui().grid.picked, "2:0", "scrolls back to it");
    s.check();
}

#[test]
fn code_is_colored_and_monospace() {
    let s = code();
    let label = s.ui().texts().iter().find(|t| t.highlight.is_some());
    let label = label.expect("the code");
    assert_eq!(label.weight, 400 + ruvi::MONO);
}

#[test]
fn undo_and_redo() {
    let mut s = code();
    s.type_text("select a");
    ctrl(&mut s, "z");
    assert_eq!(s.ui().code.text, "select ");
    ctrl(&mut s, "z");
    assert_eq!(s.ui().code.text, "");
    ctrl(&mut s, "y");
    assert_eq!(s.ui().code.text, "select ");
    s.type_text("b");
    assert_eq!(
        s.ui().code.text,
        "select b",
        "types where the step left the caret"
    );
}

#[test]
fn the_store_follows_the_caret_and_moves_it() {
    let mut s = code();
    s.type_text("abcd");
    assert_eq!(s.ui().code.changed_at, 4, "right when @change runs");
    s.press(NamedKey::ArrowLeft);
    assert_eq!(s.ui().code.caret, Sel::at(3));
    s.press(NamedKey::Tab);
    assert_eq!(s.ui().code.text, "abc  d");
    s.type_text("x");
    assert_eq!(s.ui().code.text, "abc  xd");
    ctrl(&mut s, "h");
    s.type_text("y");
    assert_eq!(s.ui().code.text, "yabc  xd");
}

#[test]
fn a_key_can_come_before_typing() {
    let mut s = code();
    s.press(NamedKey::Enter);
    assert_eq!((s.ui().code.text.as_str(), s.ui().code.picks), ("\n", 0));
    s.ui_mut().code.picking = true;
    s.update();
    s.press(NamedKey::Enter);
    assert_eq!((s.ui().code.text.as_str(), s.ui().code.picks), ("\n", 1));
}

#[test]
fn the_caret_stays_in_view() {
    let mut s = code();
    for _ in 0..30 {
        s.press(NamedKey::Enter);
    }
    s.type_text("end");
    let text = s.ui().code.text.clone();
    let r = s.place_of(&text).expect("the code");
    let bottom = r.y + 31.0 * 14.0 * 1.3;
    assert!(
        (321.0..=421.5).contains(&bottom),
        "the last line ends at {bottom}"
    );
}

#[test]
fn hints_follow_the_caret_and_typing_goes_on() {
    let mut s = code();
    s.ui_mut().code.hints = true;
    s.type_text("a");
    let one = s.place_of("a hint").expect("shown");
    s.type_text("bcd");
    let four = s.place_of("a hint").expect("shown");
    assert!(four.x > one.x + 10.0 && four.y == one.y, "{one:?} {four:?}");
    s.click("a hint");
    assert_eq!(s.clipboard(), Some("abcd"));
    s.type_text("e");
    assert_eq!(
        s.ui().code.text,
        "abcde",
        "the keyboard is back in the text"
    );
}

#[test]
fn a_hidden_text_box_gives_up_the_keyboard() {
    let mut s = code();
    s.type_text("a");
    s.ui_mut().code.shown = false;
    s.update();
    s.type_text("b");
    assert_eq!(s.ui().code.text, "a");
    s.ui_mut().code.hints = true;
    s.update();
}

#[test]
fn holds_up_under_stress() {
    crate::stress::stress(
        || table(12, 300),
        |ui, n| match n % 3 {
            0 => ui.grid.fill(n / 3 % 20, n % 400),
            1 => ui.focus(Some("code.text")),
            _ => drop(ui.grid.rows.pop()),
        },
    );
}
