//! Typing, the caret, the clipboard and moving the focus.

use ruvi::testing::Screen;
use ruvi::{Key, ModifiersState, NamedKey};

mod ui {
    ruvi::include_ui!("fields");
}

mod boxes {
    ruvi::include_ui!("text-box");
}

fn boxes() -> Screen<boxes::UiState> {
    Screen::with_size(boxes::UiState::new(), 800.0, 1000.0)
}

fn screen() -> Screen<ui::UiState> {
    Screen::new(ui::UiState::new())
}

fn ctrl<V: ruvi::View>(s: &mut Screen<V>, c: &str) {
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

#[test]
fn a_read_only_box_is_copied_from_and_not_changed() {
    let mut s = boxes();
    s.click("one two");
    s.type_text("X");
    s.press(NamedKey::Backspace);
    s.press(NamedKey::Delete);
    s.press(NamedKey::Space);
    ctrl(&mut s, "a");
    ctrl(&mut s, "x");
    assert_eq!(s.clipboard(), Some("one two"), "cut only copies");
    ctrl(&mut s, "v");
    ctrl(&mut s, "u");
    s.ime_preedit("ni");
    s.ime_commit("你");
    assert_eq!((&*s.ui().page.fixed, s.ui().page.edits), ("one two", 0));
    assert_eq!(s.ui().focused_input(), Some("page.fixed"));

    // Its state decides: what was typed before is not undone either.
    s.click("abc");
    s.press(NamedKey::End);
    s.type_text("d");
    s.ui_mut().page.locked = true;
    s.update();
    s.type_text("e");
    ctrl(&mut s, "z");
    assert_eq!(s.ui().page.free, "abcd");
    s.ui_mut().page.locked = false;
    s.update();
    ctrl(&mut s, "z");
    assert_eq!(s.ui().page.free, "abc", "now it is");
    s.press(NamedKey::End);
    s.type_text(&"y".repeat(300));
    assert_eq!(s.ui().page.free.len(), 303, "maxlength 0 is no limit");
}

#[test]
fn the_older_clipboard_keys() {
    let mut s = boxes();
    let (shift, control) = (ModifiersState::SHIFT, ModifiersState::CONTROL);
    let named = |k| Key::Named(k);
    s.click("abc");
    ctrl(&mut s, "a");
    s.press_with(control, named(NamedKey::Insert));
    assert_eq!(s.clipboard(), Some("abc"));
    s.press(NamedKey::End);
    s.press_with(shift, named(NamedKey::Insert));
    assert_eq!(s.ui().page.free, "abcabc");
    ctrl(&mut s, "a");
    s.press_with(shift, named(NamedKey::Delete));
    assert_eq!((s.clipboard(), &*s.ui().page.free), (Some("abcabc"), ""));
}

#[test]
fn a_number_box_takes_only_numbers() {
    let mut s = boxes();
    s.ui_mut().focus(Some("page.number"));
    s.type_text("-1a2.5 e");
    assert_eq!(s.ui().page.number, "-12.5");
    s.press(NamedKey::Backspace);
    assert_eq!(s.ui().page.number, "-12.");
    ctrl(&mut s, "a");
    s.type_text("x");
    assert_eq!(s.ui().page.number, "-12.", "what is selected stays");
    s.ime_commit("n: 7");
    assert_eq!(s.ui().page.number, "7");
}

#[test]
fn a_button_in_a_box_changes_it() {
    let mut s = boxes();
    s.click("milk");
    s.reader_press("Clear it");
    assert_eq!(
        (&*s.ui().page.query, s.ui().page.found),
        ("", 1),
        "@change ran"
    );
}

#[test]
fn a_box_keeps_the_keyboard_when_a_button_in_it_is_clicked() {
    let mut s = boxes();
    s.click("xy");
    s.click("wipe");
    assert_eq!(s.ui().focused_input(), Some("page.first"));
    s.type_text("new");
    assert_eq!(s.ui().page.first, "new");
    assert_eq!(s.ui().page.said, "in 1;", "it never left");
    s.click("Wipe too");
    assert_eq!(s.ui().focused_input(), None, "the same call outside it");
    assert_eq!(
        (&*s.ui().page.first, &*s.ui().page.said),
        ("", "in 1;out 1;")
    );
    s.click("wipe");
    assert_eq!(s.ui().focused_input(), None, "it didn't have it");
}

#[test]
fn a_box_hears_the_keyboard_come_and_go() {
    let mut s = boxes();
    let now = |s: &mut Screen<boxes::UiState>| std::mem::take(&mut s.ui_mut().page.said);
    s.click("xy");
    s.type_text("a");
    s.press(NamedKey::ArrowLeft);
    assert_eq!(now(&mut s), "in 1;", "once");
    s.click("Save");
    assert_eq!(now(&mut s), "out 1;saved;", "before what the button does");
    s.ui_mut().focus(Some("page.first"));
    s.update();
    s.click("|");
    assert_eq!(now(&mut s), "in 1;out 1;in 2;");
    s.press(NamedKey::Escape);
    assert_eq!(now(&mut s), "", "the second has no @blur");
}

#[test]
fn rows_have_boxes_of_their_own() {
    let mut s = boxes();
    let line = |name: &str, locked| boxes::Line {
        name: name.into(),
        locked,
    };
    s.ui_mut().page.rows = vec![line("ann", false), line("bob", true)];
    s.update();
    s.click("ann");
    s.press(NamedKey::End);
    s.type_text("a");
    s.click("bob");
    s.type_text("b");
    s.click("Save");
    let page = &s.ui().page;
    assert_eq!((&*page.rows[0].name, &*page.rows[1].name), ("anna", "bob"));
    assert_eq!(page.said, "out 0;out 1;saved;");
    // The row goes while it is typed in.
    s.click("bob");
    s.ui_mut().page.rows.truncate(1);
    s.update();
    s.type_text("z");
    assert_eq!(s.ui().focused_input(), None);
}

#[test]
fn a_reader_hears_what_is_wrong_and_what_is_fixed() {
    let mut s = boxes();
    let out = s.read_out();
    let wrong = "textinput \"Amount\" = \"\", invalid (Say how many)";
    assert!(out.contains(wrong), "{out}");
    assert!(out.contains("= \"one two\", read-only\n"), "{out}");
    s.reader_set("Amount", "12");
    let out = s.read_out();
    let right = "textinput \"Amount\" = \"12\", focused\n";
    assert!(out.contains(right), "{out}");
}

#[test]
fn holds_up_under_stress() {
    let paths = ["form.name", "form.city", "form.bio", "nothing"];
    crate::stress::stress(screen, |ui, n| ui.focus(Some(paths[n % 4])));
    crate::stress::stress(boxes, |_, _| {});
}

#[test]
fn focus_all_selects_letters_not_bytes() {
    let mut s = screen();
    s.ui_mut().form.name = "né 👩".into();
    ruvi::focus_all("form.name");
    s.update();
    s.press_with(ModifiersState::SHIFT, Key::Named(NamedKey::ArrowLeft));
    ctrl(&mut s, "c");
    assert_eq!(s.clipboard(), Some("né "));
}

#[test]
fn a_change_can_wait_until_the_typing_stops() {
    let mut s = boxes();
    s.click("?");
    s.type_text("ab");
    s.wait(0.2);
    s.type_text("c");
    s.wait(0.2);
    assert_eq!((&*s.ui().page.slow, s.ui().page.asked), ("abc", 0));
    s.wait(0.15);
    assert_eq!(s.ui().page.asked, 1, "once");
    s.wait(1.0);
    assert_eq!(s.ui().page.asked, 1);
    s.type_text("d");
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.said, "sent 2;", "not after what Enter does");
    s.type_text("e");
    s.click("Save");
    assert_eq!(s.ui().page.asked, 3, "nor once it is left");
    s.wait(1.0);
    assert_eq!(s.ui().page.asked, 3);
}
