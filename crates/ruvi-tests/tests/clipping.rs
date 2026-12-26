//! What is cut off: by `overflow-hidden` boxes, and by areas in areas.

use ruvi::testing::Screen;
use ruvi::{BoxInstance, View};

mod ui {
    ruvi::include_ui!("clipping");
}

fn screen() -> Screen<ui::UiState> {
    let mut ui = ui::UiState::new();
    ui.page.rows = ["a", "b", "c"].map(|n| ui::Row { name: n.into() }).into();
    Screen::with_size(ui, 400.0, 600.0)
}

fn drawn<'a>(s: &'a Screen<ui::UiState>, id: &str) -> &'a BoxInstance {
    let ids = s.ui().meta().box_ids;
    let i = ids.iter().position(|b| *b == Some(id)).expect(id);
    &s.drawn()[i]
}

#[test]
fn overflow_hidden_cuts_off_at_the_rounded_edge() {
    let mut s = screen();
    let wide = drawn(&s, "wide");
    assert_eq!(wide.clip, [1.0, 1.0, 78.0, 78.0], "inside the border");
    assert_eq!(wide.extra[1], 11.0, "and its corners");
    assert_eq!(drawn(&s, "round").clip[2], 0.0, "not the box itself");
    s.click_at(40.0, 20.0);
    assert_eq!(s.ui().page.hits, 1);
    s.click_at(120.0, 20.0);
    assert_eq!(s.ui().page.hits, 1, "what is cut off takes no clicks");
}

#[test]
fn children_get_square_corners() {
    let s = screen();
    assert_eq!(drawn(&s, "wide").style[0], 0.0);
    assert_eq!(drawn(&s, "inner").style[0], 8.0, "only direct children");
    assert_eq!(drawn(&s, "round").style[0], 12.0);
}

#[test]
fn overflow_hidden_in_every_row() {
    let s = screen();
    let row = s.ui().meta().lists[0].stride;
    let ids = s.ui().meta().box_ids;
    let first = ids.iter().position(|b| *b == Some("cell")).expect("cell");
    for i in 0..3 {
        let (row, cell) = (&s.drawn()[first - 1 + i * row], &s.drawn()[first + i * row]);
        assert_eq!(cell.clip, row.rect, "row {i}");
    }
}

/// The labels in a `<scroll>` are cut off by a box around it where that box
/// is, not where they were before they scrolled.
#[test]
fn labels_scroll_in_what_cuts_them_off() {
    let mut s = screen();
    let [x, y, _, h] = drawn(&s, "card").rect;
    s.point_at(x + 5.0, y + 5.0);
    s.wheel(40.0);
    s.wait(1.0);
    let end = s.labels().iter().find(|t| t.text == "Card end");
    let end = end.expect("the last one");
    assert_eq!(end.y, y);
    let clip = end.clip.expect("a clip");
    assert_eq!((clip.y, clip.h), (y, h));
}

#[test]
fn areas_scroll_inside_areas() {
    let mut s = screen();
    let outer = drawn(&s, "outer").rect;
    let at = |s: &Screen<_>, t: &str| s.place_of(t).map(|p| p.y);
    let (inner, end) = (at(&s, "in a"), at(&s, "Outer middle"));
    // The inner one first, while it can.
    let y = inner.expect("shown") + 5.0;
    s.point_at(50.0, y);
    s.wheel(30.0);
    (0..60).for_each(|_| s.tick());
    assert_eq!(at(&s, "in a"), inner.map(|y| y - 30.0));
    assert_eq!(at(&s, "Outer middle"), end);
    // Then the outer one, with all of the inner one.
    s.wheel(500.0);
    (0..120).for_each(|_| s.tick());
    let before = (at(&s, "in c"), at(&s, "Outer middle"));
    s.wheel(20.0);
    (0..60).for_each(|_| s.tick());
    assert_eq!(at(&s, "in c"), before.0.map(|y| y - 20.0));
    assert_eq!(at(&s, "Outer middle"), before.1.map(|y| y - 20.0));
    let nested = drawn(&s, "nested");
    assert_eq!(nested.clip, outer, "cut off by the outer one");
    // A click finds its way through both.
    s.click("Outer end");
    assert_eq!(s.ui().page.hits, 10);
}
