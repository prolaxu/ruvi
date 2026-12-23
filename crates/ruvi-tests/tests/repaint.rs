//! Borders and corners that follow state, and what a change costs: only one
//! that can move something lays the page out again, and labels keep their
//! buffers.

use ruvi::testing::Screen;
use ruvi::View;

mod ui {
    ruvi::include_ui!("repaint");
}
use ui::{colors, UiState};

fn screen() -> Screen<UiState> {
    Screen::new(UiState::new())
}

/// Width, color and corner radius of the box with this `id`.
fn edge(s: &Screen<UiState>, id: &str) -> (f32, [f32; 4], f32) {
    let ids = s.ui().meta().box_ids;
    let i = ids.iter().position(|b| *b == Some(id)).expect("an id");
    let b = s.ui().boxes()[i];
    (b.extra[0], b.border_color, b.style[0])
}

#[test]
fn borders_and_corners_follow_state() {
    let mut s = screen();
    assert_eq!(edge(&s, "tag"), (1.0, colors::COLD, 6.0));
    assert_eq!(edge(&s, "own"), (0.0, [0.0; 4], 4.0));
    s.ui_mut().page.hot = true;
    s.update();
    assert_eq!(edge(&s, "tag"), (2.0, colors::HOT, 12.0));
    assert_eq!(edge(&s, "own"), (3.0, colors::COLD, 4.0));
    s.ui_mut().page.big = true;
    s.update();
    assert_eq!(edge(&s, "own"), (3.0, colors::HOT, 9.0));
    s.ui_mut().page.hot = false;
    s.update();
    assert_eq!(edge(&s, "tag"), (1.0, colors::COLD, 6.0));
}

#[test]
fn only_what_can_move_lays_out_again() {
    /// Whether anything changed, and whether it needs a layout.
    fn cost(change: impl FnOnce(&mut ui::Page)) -> (bool, bool) {
        let mut ui = UiState::new();
        ui.layout(500.0, 500.0, &mut |t, size, _, _| [t.len() as f32, size]);
        change(&mut ui.page);
        (ui.sync(), ui.dirty())
    }
    assert_eq!(cost(|_| ()), (false, false));
    assert_eq!(cost(|p| p.hot = true), (true, false), "a border");
    assert_eq!(cost(|p| p.big = true), (true, false), "corners");
    assert_eq!(cost(|p| p.unseen = 1), (true, false), "not shown");
    assert_eq!(cost(|p| p.width = 50.0), (true, true), "a size");
    assert_eq!(cost(|p| p.name = "Ada".into()), (true, true), "a text");
    assert_eq!(cost(|p| p.count = 3), (true, true), "through a getter");
}

#[test]
fn labels_keep_their_buffers() {
    let mut ui = UiState::new();
    let mut show = |name: &str, count: u32| {
        ui.page.name = name.into();
        ui.page.count = count;
        ui.sync();
        let label = |i: usize| (ui.texts()[i].text.to_string(), ui.texts()[i].text.as_ptr());
        (label(1), label(2))
    };
    let (name, total) = show("Ada Lovelace", 50);
    let (name2, total2) = show("Grace", 3);
    assert_eq!((name2.0.as_str(), total2.0.as_str()), ("Grace", "6 in all"));
    assert_eq!((name.1, total.1), (name2.1, total2.1), "written in place");
}
