//! Utility classes: where they put things, and how they make text look.

use ruvi::testing::Screen;
use ruvi::{BoxInstance, TextLabel, View};

mod ui {
    ruvi::include_ui!("utilities");
}

fn page() -> Screen<ui::UiState> {
    Screen::with_size(ui::UiState::new(), 640.0, 1400.0)
}

fn all<'a>(s: &'a Screen<ui::UiState>, id: &str) -> Vec<&'a BoxInstance> {
    let ids = s.ui().meta().box_ids.iter().enumerate();
    let mine = ids.filter(|(_, i)| **i == Some(id)).map(|(i, _)| i);
    let boxes = mine.map(|i| &s.drawn()[i]);
    boxes.filter(|b| b.rect[2] > 0.0).collect()
}

fn rect(s: &Screen<ui::UiState>, id: &str) -> [f32; 4] {
    let r = all(s, id)[0].rect;
    r.map(|v| (v * 10.0).round() / 10.0)
}

fn label<'a>(s: &'a Screen<ui::UiState>, text: &str) -> &'a TextLabel {
    let mut all = s.ui().texts().iter();
    all.find(|t| t.text == text).expect(text)
}

#[test]
fn a_grid_has_cells_and_spans() {
    let s = page();
    assert_eq!(rect(&s, "a"), [0.0, 0.0, 200.0, 40.0]);
    assert_eq!(rect(&s, "b"), [220.0, 0.0, 420.0, 80.0]);
    // As tall as the tallest in its line, without a height of its own.
    assert_eq!(rect(&s, "c"), [0.0, 90.0, 420.0, 20.0]);
    assert_eq!(rect(&s, "d"), [440.0, 90.0, 200.0, 20.0]);
    assert_eq!(rect(&s, "e")[..2], [0.0, 120.0], "hidden ones take no cell");
}

#[test]
fn a_list_fills_the_cells_of_a_grid() {
    let mut s = page();
    let at = |s: &Screen<ui::UiState>| -> Vec<[f32; 4]> {
        let top = rect(s, "cards")[1];
        let r = all(s, "card").into_iter().map(|b| b.rect);
        r.map(|r| [r[0], r[1] - top, r[2], r[3]].map(f32::round))
            .collect()
    };
    let two = at(&s);
    assert_eq!(two.len(), 4, "v-if leaves one out");
    assert_eq!(two[0], [0.0, 0.0, 315.0, 61.0]);
    assert_eq!(
        two[1],
        [325.0, 0.0, 315.0, 61.0],
        "as tall as its neighbour"
    );
    assert_eq!(two[2], [0.0, 71.0, 315.0, 21.0]);
    assert_eq!(two[3][..2], [325.0, 71.0]);
    assert_eq!(rect(&s, "cards")[3], 91.6);
    // The labels go along.
    let (card, text) = (all(&s, "card")[3].rect, label(&s, "four"));
    assert!(text.x >= card[0] && text.y >= card[1] && text.y < card[1] + card[3]);

    s.resize(1000.0, 1400.0);
    let four = at(&s);
    assert_eq!(four[3][1], 0.0, "md:grid-cols-4: {four:?}");
}

#[test]
fn a_list_in_a_wrapping_row_wraps() {
    let s = page();
    let r: Vec<[f32; 2]> = all(&s, "tag")
        .iter()
        .map(|b| [b.rect[0], b.rect[1]])
        .collect();
    let y = r[0][1];
    let want = [
        [0.0, 0.0],
        [260.0, 0.0],
        [0.0, 30.0],
        [260.0, 30.0],
        [0.0, 60.0],
    ];
    assert_eq!(r, want.map(|[x, dy]| [x, y + dy]));
}

#[test]
fn what_is_left_over_is_shared() {
    let s = page();
    assert_eq!(rect(&s, "rest")[3], 160.0, "flex-1 in a column");
    let (tall, by) = (rect(&s, "tall"), rect(&s, "stretched"));
    assert_eq!((by[0], by[2], by[3]), (90.0, 550.0, tall[3]));
    assert_eq!(rect(&s, "around")[0], 80.0);
    assert_eq!(rect(&s, "evenly")[0], 106.7);
    let x = ["middle", "auto", "end"].map(|id| rect(&s, id)[0]);
    assert_eq!(x, [240.0, 240.0, 480.0]);
}

#[test]
fn placed_elements_go_by_the_whole_box() {
    let s = page();
    let [x, y, w, h] = rect(&s, "holder");
    assert_eq!((x, w, h), (0.0, 640.0, 80.0));
    assert_eq!(rect(&s, "cover"), [x, y, w, h], "padding too");
    assert_eq!(rect(&s, "corner"), [620.0, y - 4.0, 20.0, 20.0]);
    assert_eq!(rect(&s, "bottom"), [320.0, y + h - 28.0, 20.0, 20.0]);
    assert_eq!(rect(&s, "shadow"), [8.0, y + h - 4.0, 624.0, 4.0]);
}

#[test]
fn shapes_and_negative_margins() {
    let s = page();
    assert_eq!(rect(&s, "square")[2..], [160.0, 160.0]);
    assert_eq!(rect(&s, "video")[2..], [160.0, 90.0]);
    assert_eq!(rect(&s, "over")[0], rect(&s, "under")[2] - 12.0);
}

#[test]
fn borders_on_one_side_and_gradients() {
    let s = page();
    let i = ui::BOX_LINED;
    let [x, y, w, h] = s.drawn()[i].rect;
    assert_eq!(s.drawn()[i].extra[0], 0.0, "not all around");
    let red = [239.0, 68.0, 68.0].map(|v| v / 255.0);
    let (top, bottom) = (&s.drawn()[i + 1], &s.drawn()[i + 2]);
    assert_eq!(top.rect, [x, y, w, 2.0]);
    assert_eq!(bottom.rect, [x, y + h - 1.0, w, 1.0]);
    assert_eq!(top.bg_color_start[..3], red);

    let (right, left) = (all(&s, "grad")[0], all(&s, "back")[0]);
    assert_eq!((right.extra[3], left.extra[3]), (6.0, 6.0));
    assert_eq!(right.bg_color_start, left.bg_color_end);
    assert_ne!(right.bg_color_start, right.bg_color_end);
}

#[test]
fn text_looks() {
    let s = page();
    let wide = |t: &TextLabel| t.text.chars().count() as f32 * t.size / 2.0;
    let (right, center) = (label(&s, "right"), label(&s, "center"));
    assert_eq!(right.x, 640.0 - wide(right));
    assert_eq!(center.x, (640.0 - wide(center)) / 2.0);
    label(&s, "ADA LOVELACE IS HERE");
    label(&s, "Ada Lovelace");
    let styled = label(&s, "styled");
    assert!(styled.look.underline && styled.look.strike);
    assert_eq!(styled.weight, 400 + ruvi::ITALIC);
    let (spaced, after) = (label(&s, "spaced"), 40.0);
    assert_eq!(spaced.look.leading * spaced.size, after);
    let mut long = s.ui().texts().iter();
    let long = long.find(|t| t.look.lines == 2).unwrap();
    let link = label(&s, "link");
    assert_eq!((link.y - long.y).round(), (2.0 * 16.0 * 1.3_f32).round());
}

#[test]
fn hover_and_disabled() {
    let mut s = page();
    let white = label(&s, "link").color;
    s.hover("link");
    s.wait(1.0);
    let link = s.labels().iter().find(|t| t.text == "link").unwrap();
    assert_ne!(link.color[..3], white[..3], "hover:text-");
    assert!((link.color[3] - 0.5).abs() < 0.01, "hover:opacity-");

    let on = all(&s, "save")[0].bg_color_start;
    s.ui_mut().page.busy = true;
    s.update();
    let off = all(&s, "save")[0];
    assert_ne!(off.bg_color_start, on);
    assert_eq!(off.extra[2], 0.5, "disabled:opacity-50");
}
