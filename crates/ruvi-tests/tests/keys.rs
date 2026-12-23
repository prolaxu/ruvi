//! `@keydown`, `@contextmenu`, `disabled`, and typing with an input method.

use ruvi::testing::Screen;
use ruvi::{Key, ModifiersState, NamedKey};

mod ui {
    ruvi::include_ui!("keys");
}

fn screen() -> Screen<ui::UiState> {
    let mut ui = ui::UiState::new();
    ui.page.rows = ["ada", "bob", "cy"]
        .map(|n| ui::Row { name: n.into() })
        .into();
    Screen::with_size(ui, 400.0, 500.0)
}

fn save(s: &mut Screen<ui::UiState>) {
    s.press_with(ModifiersState::CONTROL, Key::Character("s".into()));
}

#[test]
fn keys_go_to_the_focused_element() {
    let mut s = screen();
    s.press(NamedKey::ArrowRight);
    assert_eq!(s.ui().page.level, 5, "nothing has the focus");
    s.click("level 5");
    s.press(NamedKey::ArrowRight);
    s.press(NamedKey::ArrowRight);
    s.press(NamedKey::ArrowLeft);
    assert!(s.shows("level 6"));
    let both = ModifiersState::CONTROL | ModifiersState::SHIFT;
    s.press_with(both, Key::Named(NamedKey::ArrowRight));
    assert!(s.shows("level 100"), "modifiers in any order");
}

#[test]
fn the_outermost_element_hears_shortcuts() {
    let mut s = screen();
    save(&mut s);
    assert_eq!(s.ui().page.saved, 1, "with no focus");
    s.click("level 5");
    save(&mut s);
    s.click("Name");
    save(&mut s);
    assert_eq!(s.ui().page.saved, 3, "from anything inside it");
    assert_eq!(s.ui().page.name, "", "and it types nothing");
    s.press(NamedKey::ArrowDown);
    assert_eq!(s.ui().page.at, "down", "keys a text box has no use for");
}

#[test]
fn a_key_in_a_list_knows_its_row() {
    let mut s = screen();
    s.click("bob");
    s.press(NamedKey::Delete);
    assert!(s.shows("ada") && !s.shows("bob") && s.shows("cy"));
}

#[test]
fn right_click_opens_a_menu_at_the_pointer() {
    let mut s = screen();
    s.right_click("cy");
    assert_eq!(s.ui().page.at, "cy", "the innermost handler, with its row");
    let (row, copy) = (s.place_of("cy"), s.place_of("Copy"));
    let (row, copy) = (row.expect("row"), copy.expect("menu"));
    assert!(row.contains(row.x + 4.0, copy.y), "{row:?} {copy:?}");
    assert_eq!(copy.x, 8.0, "but not over the window's edge");
    assert_eq!(s.ui().page.clicks, 0, "it is not a click");
    s.click("Paste");
    assert_eq!(
        (s.ui().page.at.as_str(), s.ui().page.menu),
        ("paste", false)
    );
    s.right_click("level 5");
    assert_eq!(s.ui().page.at, "page", "the one around it");
}

#[test]
fn arrows_move_in_an_open_menu() {
    let mut s = screen();
    s.click("bob");
    s.right_click("bob");
    s.press(NamedKey::ArrowDown);
    s.press(NamedKey::ArrowDown);
    s.press(NamedKey::ArrowDown);
    s.press(NamedKey::ArrowUp);
    s.press(NamedKey::Enter);
    assert_eq!(
        (s.ui().page.at.as_str(), s.ui().page.menu),
        ("paste", false)
    );
    // Closed, it gives the focus back.
    s.press(NamedKey::Delete);
    assert!(!s.shows("bob"));
}

#[test]
fn disabled_takes_no_input() {
    let mut s = screen();
    s.click("Name");
    s.type_text("a");
    s.ui_mut().page.off = true;
    s.update();
    s.type_text("b");
    assert_eq!(s.ui().page.name, "a", "it had the keyboard");
    s.click("a");
    s.type_text("c");
    s.click("level 5");
    s.press(NamedKey::ArrowRight);
    let page = &s.ui().page;
    assert_eq!(
        (page.name.as_str(), page.level, page.clicks),
        ("a", 5, 0),
        "neither clicks nor keys"
    );
    // Tab goes past both, to the first row.
    s.press(NamedKey::Tab);
    s.press(NamedKey::Delete);
    assert!(!s.shows("ada"));
}

#[test]
fn an_input_method_composes_before_it_types() {
    let mut s = screen();
    s.click("Name");
    s.ime_preedit("ni");
    assert_eq!(s.ui().page.name, "", "not typed yet");
    s.ime_preedit("");
    s.ime_commit("你好");
    assert_eq!(s.ui().page.name, "你好");
    s.type_text("!");
    assert!(s.shows("你好!"));
}
