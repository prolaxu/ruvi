//! `left` and `top`, `<line>`, and what a `@drag` is told.

use ruvi::testing::Screen;

mod ui {
    ruvi::include_ui!("free");
}

fn page() -> Screen<ui::UiState> {
    Screen::with_size(ui::UiState::new(), 600.0, 400.0)
}

fn rect(s: &Screen<ui::UiState>, i: usize) -> [f32; 4] {
    s.drawn()[i].rect
}

#[test]
fn they_go_where_they_say_and_take_no_room() {
    let s = page();
    // From the corner of the column, padding or not.
    assert_eq!(rect(&s, ui::BOX_MOVING), [100.0, 50.0, 80.0, 40.0]);
    let [x, y, w, _] = rect(&s, ui::BOX_CORNER);
    assert_eq!((x, y), (0.0, 300.0));
    assert!(w < 60.0, "as wide as its content: {w}");
    let (first, second) = (s.place_of("First"), s.place_of("Second"));
    assert_eq!(
        second.unwrap().y - first.unwrap().y,
        48.0,
        "one gap between those in the flow"
    );
}

#[test]
fn a_drag_tells_how_far_and_when_it_ends() {
    let mut s = page();
    s.drag_at((130.0, 80.0), (190.0, 100.0));
    assert_eq!((s.ui().free.x, s.ui().free.y), (160.0, 70.0));
    assert_eq!(s.ui().free.dropped, 1);
    assert_eq!(rect(&s, ui::BOX_MOVING)[..2], [160.0, 70.0]);
    s.drag_at((330.0, 250.0), (340.0, 200.0));
    let two = &s.ui().free.notes[1];
    assert_eq!((two.x, two.y), (310.0, 170.0));
    assert_eq!(
        s.ui().free.steps,
        2,
        "pressed and moved; the end isn't asked for"
    );
}

#[test]
fn a_line_is_a_box_around_its_ends() {
    let mut s = page();
    // From 10,100 up to 100,50, with room for the stroke.
    assert_eq!(rect(&s, ui::BOX_WIRE), [8.0, 48.0, 94.0, 54.0]);
    assert_eq!(s.drawn()[ui::BOX_WIRE].extra[3], 5.0, "rising, curved");
    s.ui_mut().free.y = 180.0;
    s.update();
    assert_eq!(s.drawn()[ui::BOX_WIRE].extra[3], 4.0, "falling");
}

#[test]
fn percentages_follow_the_size_of_what_they_are_in() {
    let mut s = page();
    let [x, y, w, h] = rect(&s, ui::BOX_WIDE);
    assert_eq!(
        rect(&s, ui::BOX_ACROSS),
        [x - 2.0, y - 2.0, w / 2.0 + 4.0, h + 4.0]
    );
    s.resize(900.0, 400.0);
    assert_eq!(rect(&s, ui::BOX_ACROSS)[2], (w + 300.0) / 2.0 + 4.0);
}

#[test]
fn an_action_takes_any_values() {
    let mut s = page();
    s.click("Say Two");
    assert_eq!(s.ui().free.said, "2 Two, hi true 3");
}

/// Labels are drawn after the boxes they are on, but not over what covers
/// them. Skipped where there is no GPU to draw with.
#[test]
fn what_is_on_top_covers_labels_too() {
    let mut s = page();
    let first = s.place_of("First").expect("shown");
    let path = std::env::temp_dir().join(format!("ruvi-cover-{}.ppm", std::process::id()));
    // The colors in a strip across the start of the first label.
    let colors = |s: &mut Screen<ui::UiState>| {
        match s.screenshot(&ui::WINDOW, &path) {
            Err(ruvi::Error::NoAdapter) => return None,
            r => r.expect("drawn"),
        }
        let ppm = std::fs::read(&path).expect("written");
        let _ = std::fs::remove_file(&path);
        let px = &ppm[ppm.len() - 600 * 400 * 3..];
        let row = (first.y + first.h / 2.0) as usize * 600;
        let strip = (first.x as usize..(first.x + 20.0) as usize).map(|x| {
            let at = (row + x) * 3;
            [px[at], px[at + 1], px[at + 2]]
        });
        Some(strip.collect::<std::collections::HashSet<_>>().len())
    };
    let Some(before) = colors(&mut s) else { return };
    assert!(before > 1, "the label shows");
    // The second note is drawn later: put it over the label.
    (s.ui_mut().free.notes[1].x, s.ui_mut().free.notes[1].y) = (10.0, 15.0);
    s.ui_mut().free.notes[1].name = String::new();
    s.update();
    assert_eq!(colors(&mut s), Some(1), "only the note's own color");
}

#[test]
fn holds_up_under_stress() {
    crate::stress::stress(page, |_, _| {});
}
