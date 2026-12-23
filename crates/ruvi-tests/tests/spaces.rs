//! Padding, gap and shadow that follow state.

use ruvi::testing::Screen;
use ruvi::View;

mod ui {
    ruvi::include_ui!("spaces");
}

fn page() -> Screen<ui::UiState> {
    let mut s = Screen::with_size(ui::UiState::new(), 400.0, 800.0);
    s.ui_mut().page.pad = 5.0;
    s.update();
    s
}

fn rect(s: &Screen<ui::UiState>, id: &str) -> [f32; 4] {
    let i = s.ui().meta().box_ids.iter().position(|b| *b == Some(id));
    s.ui().boxes()[i.expect("a box with that id")].rect
}

#[test]
fn padding_and_gap_pick_between_values() {
    let mut s = page();
    let [x, y, w, h] = rect(&s, "picked");
    // 10 20 30 40 around two boxes of 40, with 9 between them.
    assert_eq!((w, h), (40.0 + 89.0 + 20.0, 10.0 + 40.0 + 30.0));
    assert_eq!(rect(&s, "a")[..2], [x + 40.0, y + 10.0]);
    assert_eq!(rect(&s, "b")[0], x + 40.0 + 49.0);
    let below = rect(&s, "number")[1];

    s.ui_mut().page.small = true;
    s.update();
    let [x, y, w, h] = rect(&s, "picked");
    assert_eq!((w, h), (4.0 + 81.0 + 4.0, 2.0 + 40.0 + 2.0));
    assert_eq!(rect(&s, "a")[..2], [x + 4.0, y + 2.0]);
    assert_eq!(rect(&s, "b")[0], x + 4.0 + 41.0);
    assert_eq!(rect(&s, "number")[1], below - 36.0, "what follows moves up");
    s.check();
}

#[test]
fn padding_follows_a_number_and_is_never_negative() {
    let mut s = page();
    assert_eq!(rect(&s, "number")[2..], [50.0, 50.0]);
    // `min-h-20` counts the padding, and its content stays in the middle.
    let (tall, inner) = (rect(&s, "tall"), rect(&s, "inner"));
    assert_eq!(tall[3], 80.0);
    assert_eq!(inner[1] - tall[1], 36.0);
    s.ui_mut().page.pad = 50.0;
    s.update();
    assert_eq!(rect(&s, "number")[2..], [140.0, 140.0]);
    assert_eq!(rect(&s, "tall")[3], 108.0, "taller than its min-height");
    s.ui_mut().page.pad = -8.0;
    s.update();
    assert_eq!(rect(&s, "number")[2..], [40.0, 40.0]);
    s.check();
}

#[test]
fn a_class_changes_one_side_and_leaves_the_others() {
    let mut s = page();
    let [x, _, w, _] = rect(&s, "class");
    assert_eq!(w, 12.0 + 40.0 + 24.0 + 40.0 + 12.0);
    assert_eq!(rect(&s, "c")[0], x + 12.0);
    s.ui_mut().page.small = true;
    s.update();
    assert_eq!(rect(&s, "class")[2], 32.0 + 40.0 + 4.0 + 40.0 + 12.0);
    assert_eq!(rect(&s, "c")[0], x + 32.0);
    s.ui_mut().page.on = true;
    s.update();
    assert_eq!(rect(&s, "class")[2], 32.0 + 40.0 + 4.0 + 40.0);
    s.check();
}

#[test]
fn a_shadow_comes_and_goes() {
    let mut s = page();
    let shadow = |s: &Screen<ui::UiState>| {
        let i = s
            .ui()
            .meta()
            .box_ids
            .iter()
            .position(|b| *b == Some("shadow"));
        let b = s.ui().boxes()[i.unwrap()];
        ([b.style[2], b.style[3], b.style[1]], b.shadow_color)
    };
    assert_eq!(shadow(&s), ([0.0; 3], [0.0; 4]));
    s.ui_mut().page.on = true;
    s.update();
    assert_eq!(shadow(&s), ([1.0, 2.0, 3.0], [1.0, 0.0, 0.0, 1.0]));
    s.check();
}

#[test]
fn each_row_of_a_list_has_its_own_padding() {
    let mut s = page();
    s.ui_mut().page.rows = vec![ui::Row { deep: 0.0 }, ui::Row { deep: 12.0 }];
    s.update();
    let red = |b: &&ruvi::BoxInstance| b.bg_color_start == [1.0, 0.0, 0.0, 1.0] && b.rect[3] > 0.0;
    let rows: Vec<f32> = s.drawn().iter().filter(red).map(|b| b.rect[3]).collect();
    assert_eq!(rows, [8.0, 20.0]);
    s.check();
}
