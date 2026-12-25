//! What a screen reader is told, and what it does.

use ruvi::testing::Screen;

mod ui {
    ruvi::include_ui!("reader");
}

fn screen() -> Screen<ui::UiState> {
    let mut s = Screen::with_size(ui::UiState::new(), 700.0, 900.0);
    s.ui_mut().page.items = [(1, "ann"), (2, "bob")]
        .map(|(id, name)| ui::Thing {
            id,
            name: name.into(),
        })
        .into();
    s.update();
    s
}

#[test]
fn names_what_is_on_screen() {
    let mut s = screen();
    let want = r#"heading "Settings"
button "Save"
button "Delete it all"
button "Later", disabled
button "Refresh"
checkbox "Sync", not checked
switch "Dark mode", checked
text "Volume"
text "40"
slider "Volume" = 40
textinput "Name" = "" (like "Anna")
multilinetextinput "Notes" = "one two\nthree"
combobox "Language" = "English", closed
tablist
  tab "One", selected
  tab "Two"
progressindicator = 40
list
  listitem
    text "ann"
    button "Remove ann"
  listitem
    text "bob"
    button "Remove bob"
"#;
    assert_eq!(s.read_out(), want);
    s.check();
}

#[test]
fn follows_the_state_and_the_focus() {
    let mut s = screen();
    s.click("Sync");
    s.click("Two");
    s.click("Notes");
    let out = s.read_out();
    assert!(out.contains("checkbox \"Sync\", checked"), "{out}");
    assert!(out.contains("tab \"Two\", selected"), "{out}");
    let notes = "multilinetextinput \"Notes\" = \"one two\\nthree\", focused";
    assert!(out.contains(notes), "{out}");
}

#[test]
fn an_open_dialog_is_all_there_is() {
    let mut s = screen();
    s.ui_mut().page.open = true;
    s.update();
    let want = "dialog \"Delete all?\"\n  text \"Delete all?\"\n  button \"Cancel\"\n";
    assert_eq!(s.read_out(), want);
}

#[test]
fn a_message_is_read_beside_the_page() {
    let mut s = screen();
    s.ui_mut().page.told = true;
    s.update();
    let out = s.read_out();
    assert!(out.starts_with("heading \"Settings\""), "{out}");
    assert!(out.contains("status\n  text \"Saved it\""), "{out}");
}

#[test]
fn a_reader_uses_the_controls() {
    let mut s = screen();
    s.reader_press("Save");
    s.reader_press("Sync");
    s.reader_press("Remove ann");
    let page = &s.ui().page;
    assert_eq!((page.saved, page.sync, page.items.len()), (1, true, 1));

    s.reader_set("Volume", "75");
    assert_eq!(s.ui().page.volume, 75.0);
    s.reader_step("Volume", true);
    s.reader_step("Volume", true);
    s.reader_step("Volume", false);
    assert_eq!(s.ui().page.volume, 76.0);

    s.reader_set("Name", "Zoë");
    s.reader_set("Name", "12");
    assert_eq!(s.ui().page.name, "12");
    s.type_text("3");
    assert_eq!(s.ui().page.name, "123", "it has the keyboard, at the end");

    s.reader_press("Delete it all");
    s.reader_press("Cancel");
    assert!(!s.ui().page.open);
}

#[test]
#[should_panic(expected = "no control is named")]
fn a_disabled_button_stays_off() {
    screen().reader_press("Later");
}

#[test]
fn holds_up_under_stress() {
    crate::stress::stress(screen, |_, _| {});
}
