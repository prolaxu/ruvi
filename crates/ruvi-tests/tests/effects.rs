//! `opacity`, `animate-*`, `arc`, and `<overlay timeout>`.

use ruvi::testing::Screen;

mod ui {
    ruvi::include_ui!("effects");
}

fn screen() -> Screen<ui::UiState> {
    let mut ui = ui::UiState::new();
    ui.page.rows = [1.0, 0.25].map(|on| ui::Row { on }).into();
    Screen::with_size(ui, 400.0, 500.0)
}

/// How solid the boxes that are drawn are.
fn alphas(s: &Screen<ui::UiState>) -> Vec<f32> {
    let boxes = s.drawn().iter().filter(|b| b.rect[2] > 0.0);
    boxes
        .map(|b| b.bg_color_start[3])
        .filter(|a| *a > 0.0)
        .collect()
}

#[test]
fn opacity_fades_all_inside() {
    let mut s = screen();
    assert_eq!(alphas(&s), [0.5, 0.25, 1.0, 0.25], "nested ones multiply");
    s.ui_mut().page.shade = 1.0;
    s.ui_mut().page.rows[1].on = 0.75;
    s.update();
    assert_eq!(alphas(&s), [1.0, 0.5, 1.0, 0.75]);
}

#[test]
fn an_arc_follows_state() {
    let mut s = screen();
    let arcs = |s: &Screen<ui::UiState>| -> Vec<[f32; 2]> {
        let drawn = s.drawn().iter().filter(|b| b.rect[2] > 0.0);
        let arcs = drawn.filter(|b| b.extra[3] > 0.0);
        arcs.map(|b| [b.extra[2], b.extra[3]]).collect()
    };
    assert_eq!(arcs(&s), [[0.0, 0.25]]);
    s.ui_mut().page.done = 0.75;
    s.update();
    assert_eq!(arcs(&s), [[0.0, 0.75]]);
}

#[test]
fn a_toast_closes_by_itself() {
    let mut s = screen();
    s.ui_mut().page.toast = true;
    s.update();
    s.wait(3.0);
    assert!(s.shows("Saved"));
    // Not while the pointer is on it: someone is reading.
    s.hover("Saved");
    s.wait(10.0);
    assert!(s.shows("Saved"));
    s.point_at(10.0, 400.0);
    s.wait(3.0);
    assert!(s.shows("Saved"));
    s.wait(2.0);
    assert!(!s.shows("Saved") && !s.ui().page.toast);
    // Again, from the start.
    s.ui_mut().page.toast = true;
    s.update();
    s.wait(3.0);
    assert!(s.shows("Saved"));
}

#[test]
fn holds_up_under_stress() {
    crate::stress::stress(screen, |_, _| {});
}
