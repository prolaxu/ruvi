//! Long text and narrow windows: what wraps, what shrinks, what stays.

use ruvi::testing::Screen;
use ruvi::View;

mod ui {
    ruvi::include_ui!("narrow");
}

const LONG: &str = "a label of many words that is far too long for the line";

fn screen(width: f32) -> Screen<ui::UiState> {
    Screen::with_size(ui::UiState::new(), width, 600.0)
}

/// The box with this id, as laid out.
fn rect(s: &Screen<ui::UiState>, id: &str) -> [f32; 4] {
    let ids = s.ui().meta().box_ids;
    let i = ids.iter().position(|b| *b == Some(id)).expect(id);
    s.ui().boxes()[i].rect
}

#[test]
fn a_box_as_wide_as_its_text_stops_at_the_window() {
    let mut s = screen(200.0);
    assert_eq!(rect(&s, "fit")[2], 26.0, "2 letters of 5, and the padding");
    s.ui_mut().page.label = LONG.into();
    s.update();
    let [x, _, w, h] = rect(&s, "fit");
    assert!(w > 140.0 && x + w <= 184.0, "{w}");
    assert_eq!(h, 16.0 + 2.0 * 13.0, "two lines");
    s.resize(1000.0, 600.0);
    assert_eq!(rect(&s, "fit")[2], 16.0 + 5.0 * LONG.len() as f32);
}

#[test]
fn a_long_label_leaves_room_for_what_is_beside_it() {
    let mut s = screen(200.0);
    s.ui_mut().page.label = LONG.into();
    s.update();
    assert_eq!(rect(&s, "mark")[2], 20.0);
    let [x, _, w, _] = rect(&s, "badge");
    assert_eq!(w, 20.0);
    assert!(x + w <= 184.5, "inside the padding: {x}");
    assert_eq!(s.count(LONG), 2, "both are still there");
}

#[test]
fn containers_shrink_to_their_longest_word() {
    let s = screen(400.0);
    let widths = |s: &Screen<_>| ["a", "b", "c"].map(|id| rect(s, id)[2]);
    assert_eq!(widths(&s), [90.0, 90.0, 20.0]);
    let s = screen(164.0);
    let [a, b, c] = widths(&s);
    assert_eq!(c, 20.0, "one word has nothing to give");
    assert_eq!(a, b);
    assert!((25.0..=48.0).contains(&a), "{a}");
    let [x, _, w, _] = rect(&s, "c");
    assert!(x + w <= 148.5);
}

#[test]
fn content_is_centered_in_a_minimum_height() {
    let s = screen(400.0);
    let [_, y, w, h] = rect(&s, "min");
    assert_eq!((w, h), (20.0, 40.0));
    let texts = s.ui().texts();
    let t = texts.iter().rfind(|t| t.text == "Save").expect("the label");
    assert_eq!(t.y, y + (40.0 - 13.0) / 2.0);
}
