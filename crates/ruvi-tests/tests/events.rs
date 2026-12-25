//! `$emit('picked', value)` and `$event`, and `v-model:title`.

use ruvi::testing::Screen;

mod ui {
    ruvi::include_ui!("events");
}

/// Bigger than an `f32` holds exactly.
const BIG: u64 = 9_007_199_254_740_993;

fn screen() -> Screen<ui::UiState> {
    let mut s = Screen::new(ui::UiState::new());
    s.ui_mut().page.people = [(BIG, "Bob"), (1, "Cy")]
        .map(|(id, name)| ui::Person {
            id,
            name: name.into(),
        })
        .into();
    s.update();
    s
}

#[test]
fn a_handler_gets_the_value() {
    let mut s = screen();
    s.click("Ada");
    assert_eq!(s.ui().page.picked, 7);
    s.click("greet Ada");
    assert_eq!(s.ui().page.said, "Hi Ada");
    s.click("close Ada");
    assert!(s.ui().page.closed);
}

#[test]
fn from_a_list_row() {
    let mut s = screen();
    s.click("Bob");
    assert_eq!(s.ui().page.picked, BIG, "whole, not rounded");
    s.click("greet Cy");
    assert_eq!(s.ui().page.said, "1: Hi Cy", "the index, then the value");
    s.click("close Bob");
    assert_eq!(
        (s.ui().page.said.as_str(), s.ui().page.closed),
        ("Bob", true)
    );
    s.click("close Cy");
    assert!(!s.ui().page.closed);
}

#[test]
fn passed_on_by_the_parent() {
    let mut s = screen();
    s.click("Nested");
    assert_eq!(s.ui().page.picked, 10);
}

#[test]
fn models_with_names() {
    let mut s = screen();
    s.click("flip");
    s.click("grow");
    s.click("grow");
    assert_eq!((s.ui().page.on, s.ui().page.size), (true, 2));
    s.ui_mut().focus(Some("page.title"));
    s.type_text("Hello");
    assert_eq!(s.ui().page.title, "Hello");
    assert!(s.shows("Hello"));
}

#[test]
fn from_a_list_inside_the_component() {
    let mut s = screen();
    s.click("tap Cy");
    assert_eq!(s.ui().page.said, "Cy");
    s.click("at Cy");
    assert_eq!(s.ui().page.picked, 1);
    s.click("at Bob");
    assert_eq!(s.ui().page.picked, 0);
}

#[test]
fn holds_up_under_stress() {
    crate::stress::stress(screen, |_, _| {});
}
