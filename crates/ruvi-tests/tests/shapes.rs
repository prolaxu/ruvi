//! Corners, borders, rings, lines between, letters and pointers:
//! `ui/shapes.rui`.

use crate::{close, places};
use ruvi::testing::Screen;
use ruvi::{BoxInstance, CursorIcon, View};

mod ui {
    ruvi::include_ui!("shapes");
}

fn screen() -> Screen<ui::UiState> {
    Screen::with_size(ui::UiState::new(), 800.0, 1400.0)
}

fn shape(s: &Screen<ui::UiState>, id: &str) -> BoxInstance {
    let mut ids = s.ui().meta().box_ids.iter();
    s.ui().boxes()[ids.position(|b| *b == Some(id)).expect("shows")]
}

/// The lines in what has this `id`: thin boxes with a color.
fn lines(s: &Screen<ui::UiState>, id: &str) -> Vec<[f32; 4]> {
    let around = shape(s, id).bounds();
    let all = s.ui().boxes().iter();
    let thin = all.filter(|b| b.rect[2].min(b.rect[3]) <= 2.0 && b.bg_color_start[3] > 0.0);
    let own = thin.filter(|b| b.rect[2] > 0.0 && around.contains(b.rect[0], b.rect[1]));
    own.map(|b| b.rect).collect()
}

#[test]
fn corners_and_borders_go_to_the_renderer() {
    let s = screen();
    let kind = |id: &str| (shape(&s, id).style[0], shape(&s, id).extra[3]);
    assert_eq!(kind("top"), (8.0, 8.0 + 3.0));
    assert_eq!(kind("one"), (12.0, 8.0 + 11.0));
    assert_eq!(kind("turned"), (12.0, 8.0 + 9.0 + 16.0));
    assert_eq!(kind("dashed"), (8.0, 8.0 + 15.0 + 64.0));
    assert_eq!(kind("dotted"), (0.0, 8.0 + 15.0 + 128.0));
}

#[test]
fn a_ring_is_around_it() {
    let s = screen();
    let ring = |id: &str| {
        let [x, y, w, h] = shape(&s, id).rect;
        let all = s.ui().boxes().iter();
        let around = all.filter(|b| b.rect[0] < x && b.rect[1] < y && b.extra[0] == 2.0);
        let r = around.min_by(|a, b| (a.rect[1] - y).abs().total_cmp(&(b.rect[1] - y).abs()));
        let r = r.expect("a ring");
        assert!(close(r.rect[2] - w, 2.0 * (x - r.rect[0])) && close(r.rect[3] - h, r.rect[2] - w));
        (x - r.rect[0], r.style[0])
    };
    assert_eq!(ring("ringed"), (2.0, 10.0));
    assert_eq!(ring("offset"), (4.0, 0.0));
}

#[test]
fn lines_between_but_not_before_the_first() {
    let mut s = screen();
    let x: Vec<f32> = lines(&s, "cols").iter().map(|r| r[0]).collect();
    assert_eq!(x, [16.0 + 40.0, 16.0 + 80.0]);
    let count = |s: &Screen<ui::UiState>| lines(s, "rows").len();
    assert_eq!(count(&s), 3, "y1 is the first, then three rows");
    let top = shape(&s, "rows").rect[1];
    assert!(lines(&s, "rows").iter().all(|r| r[1] > top && r[3] == 2.0));
    s.ui_mut().page.first = true;
    s.update();
    assert_eq!(count(&s), 4, "y1 has one before it now");
    assert_eq!(lines(&s, "slotted").len(), 1, "what fills a slot too");
}

#[test]
fn letters_apart_and_from_side_to_side() {
    let s = screen();
    let find = |text: &str| {
        let mut all = s.ui().texts().iter();
        all.find(|t| t.text.starts_with(text)).expect("shows")
    };
    assert_eq!(find("letters").weight, 400 + 5 * 4000);
    assert_eq!(find("words").look.align, 3);
}

#[test]
fn the_pointer_has_shapes() {
    let mut s = screen();
    let middle = |s: &Screen<ui::UiState>, id: &str| {
        let [x, y, w, h] = places(s, id)[0];
        (x + w / 2.0, y + h / 2.0)
    };
    let mut over = |id: &str, dx: f32| {
        let (x, y) = middle(&s, id);
        s.point_at(x + dx, y + dx);
        s.cursor()
    };
    assert_eq!(over("top", 0.0), CursorIcon::Default);
    assert_eq!(over("grab", 10.0), CursorIcon::Grab);
    assert_eq!(over("inner", 0.0), CursorIcon::Pointer, "a button in it");
    assert_eq!(
        over("no", 0.0),
        CursorIcon::NotAllowed,
        "its own, though it is one"
    );
}

#[test]
fn it_has_no_issues() {
    screen().check();
}
