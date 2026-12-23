//! Typing, the caret, the clipboard and moving the focus.

use ruvi::testing::Screen;
use ruvi::{Key, ModifiersState, NamedKey};

mod ui {
    ruvi::include_ui!("fields");
}

fn screen() -> Screen<ui::UiState> {
    Screen::new(ui::UiState::new())
}

fn ctrl(s: &mut Screen<ui::UiState>, c: &str) {
    s.press_with(ModifiersState::CONTROL, Key::Character(c.into()));
}

#[test]
fn tab_types_and_submits() {
    let mut s = screen();
    s.press(NamedKey::Tab);
    s.type_text("Ada Lovelace");
    assert_eq!(s.ui().form.name, "Ada L", "maxlength");
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().form.sent, 1);

    s.press(NamedKey::Tab);
    s.type_text("Rome");
    assert_eq!(s.ui().form.city, "Rome");
    s.press_with(ModifiersState::SHIFT, Key::Named(NamedKey::Tab));
    s.press(NamedKey::Backspace);
    assert_eq!(s.ui().form.name, "Ada ", "back in the first field");

    // Past the last field is the button; Enter presses it.
    for _ in 0..3 {
        s.press(NamedKey::Tab);
    }
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().form.sent, 11);
}

#[test]
fn copy_cut_and_paste() {
    let mut s = screen();
    s.press(NamedKey::Tab);
    s.type_text("abc");
    ctrl(&mut s, "a");
    ctrl(&mut s, "c");
    assert_eq!(s.clipboard(), Some("abc"));
    ctrl(&mut s, "x");
    assert_eq!(s.ui().form.name, "");
    let edits = s.ui().form.edits;
    s.press(NamedKey::Tab);
    ctrl(&mut s, "v");
    ctrl(&mut s, "v");
    assert_eq!(s.ui().form.city, "abcabc");
    assert_eq!(edits, 4, "@change ran for three letters and the cut");
}

#[test]
fn a_click_places_the_caret_and_a_double_click_takes_a_word() {
    let mut s = screen();
    s.click("one two"); // on the first letter
    s.type_text("X");
    assert_eq!(s.ui().form.bio, "Xone two");
    s.click("Xone two");
    s.click("Xone two");
    s.type_text("1");
    assert_eq!(s.ui().form.bio, "1 two");
    s.click("Name");
    s.type_text("!");
    assert_eq!(s.ui().form.bio, "1 two", "a click elsewhere leaves it");
}

#[test]
fn up_and_down_follow_the_lines_on_screen() {
    let mut s = screen();
    s.click("one two");
    s.press(NamedKey::End);
    s.press(NamedKey::Enter);
    s.type_text("three");
    s.press(NamedKey::ArrowUp);
    s.type_text("-");
    assert_eq!(s.ui().form.bio, "one t-wo\nthree");
}
