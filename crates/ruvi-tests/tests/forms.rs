//! `<form>` and `rules` with every kind of field, in the rows of lists and in
//! dialogs, and the kit's words in another language.

use ruvi::testing::Screen;
use ruvi::{ModifiersState, NamedKey};

mod ui {
    ruvi::include_ui!("forms");
}

fn screen() -> Screen<ui::UiState> {
    Screen::with_size(ui::UiState::new(), 1200.0, 1600.0)
}

fn count(s: &Screen<ui::UiState>, text: &str) -> usize {
    s.texts().iter().filter(|t| **t == text).count()
}

#[test]
fn has_no_issues() {
    screen().check();
}

#[test]
fn survives_a_monkey() {
    for seed in 0..6 {
        screen().monkey(seed, 200);
    }
}

/// All in the first form is right after it, but for `but`.
fn fill(s: &mut Screen<ui::UiState>) {
    let page = &mut s.ui_mut().page;
    page.note = "hello".into();
    page.day = "2026-01-02".into();
    page.at = "10:00".into();
    page.size = "s".into();
    page.city = "Rome".into();
    page.locked = "yes".into();
    s.update();
}

#[test]
fn every_kind_of_field_has_rules() {
    let mut s = screen();
    s.ui_mut().page.seats = 1.0;
    s.ui_mut().page.nick = "x".into();
    s.update();
    s.click("Send all");
    // The note, the day, the time, the size, the city and the locked one.
    assert_eq!(count(&s, "This is needed"), 6, "{:?}", s.texts());
    assert!(s.shows("Mindestens 2") && s.shows("Not x"));
    assert_eq!(s.ui().page.sent, "");
    assert_eq!(s.ui().focused_input(), Some("page.note"));
    fill(&mut s);
    assert_eq!(
        count(&s, "This is needed"),
        0,
        "as soon as the state is right"
    );
    s.ui_mut().page.seats = 2.0;
    s.ui_mut().page.nick.clear();
    s.update();
    s.click("Send all");
    assert_eq!(s.ui().page.sent, "all ");
}

#[test]
fn a_field_that_is_away_or_off_is_not_looked_at() {
    let mut s = screen();
    fill(&mut s);
    s.ui_mut().page.more = true;
    s.ui_mut().page.locked.clear();
    s.update();
    s.click("Send all");
    assert_eq!(count(&s, "This is needed"), 2);
    s.ui_mut().page.off = true;
    s.update();
    assert_eq!(count(&s, "This is needed"), 1, "disabled");
    s.ui_mut().page.more = false;
    s.update();
    s.ui_mut().page.more = true;
    s.update();
    assert_eq!(
        count(&s, "This is needed"),
        0,
        "it starts anew when it is back"
    );
    s.ui_mut().page.more = false;
    s.update();
    s.click("Send all");
    assert_eq!(s.ui().page.sent, "all ");
}

#[test]
fn enter_submits_unless_it_has_something_to_do() {
    let mut s = screen();
    fill(&mut s);
    // Its own @submit.
    s.click("Search");
    s.press(NamedKey::Enter);
    assert_eq!((s.ui().page.looked, s.ui().page.sent.as_str()), (1, ""));
    // A new line; with Ctrl it submits.
    s.click("Note");
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.sent, "");
    s.press_with(ModifiersState::CONTROL, NamedKey::Enter.into());
    assert_eq!(s.ui().page.sent, "all ");
    // What is typed counts first.
    let n = s.ui().page.seats;
    assert_eq!(n, 5.0);
    s.ui_mut().page.sent.clear();
    s.click("5");
    s.press_with(ModifiersState::CONTROL, ruvi::Key::Character("a".into()));
    s.type_text("1");
    s.press(NamedKey::Enter);
    assert!(s.ui().page.seats == 1.0 && s.shows("Mindestens 2"));
    assert_eq!(s.ui().page.sent, "");
    s.type_text("2");
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.sent, "all ");
    // The hour in the panel of the time isn't a field of the form.
    s.ui_mut().page.sent.clear();
    s.click("10:00");
    s.click_nth("10", 0);
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.sent, "");
}

#[test]
fn enter_picks_from_an_open_list() {
    let mut s = screen();
    fill(&mut s);
    s.ui_mut().page.city.clear();
    s.update();
    s.click("City");
    s.type_text("R");
    s.press(NamedKey::ArrowDown);
    s.press(NamedKey::Enter);
    assert_eq!(
        (s.ui().page.city.as_str(), s.ui().page.sent.as_str()),
        ("Rome", "")
    );
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.sent, "all ", "and then it submits");
}

#[test]
fn each_row_has_a_form() {
    let mut s = screen();
    s.click("Save 0");
    assert_eq!(s.ui().page.sent, "Ada ");
    s.click("Save 1");
    assert_eq!(s.ui().page.sent, "Ada ");
    assert_eq!(count(&s, "This is needed"), 1);
    assert_eq!(s.ui().focused_input(), Some("page.guests[].name"));
    s.type_text("Bo");
    assert_eq!(
        s.ui().page.guests[1].name,
        "Bo",
        "the right row has the keyboard"
    );
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.sent, "Ada Bo ");
    s.click_nth("Mail", 2);
    s.type_text("Grace");
    assert!(s.shows("Keine E-Mail-Adresse"));
    s.ui_mut().page.guests[1].name.clear();
    s.update();
    s.click("Second");
    assert_eq!(count(&s, "This is needed"), 1, "ruvi::submit(\"guest[1]\")");
    // A row less: what was wrong in the last one is gone with it.
    s.ui_mut().page.guests.truncate(1);
    s.update();
    assert_eq!(
        count(&s, "This is needed") + count(&s, "Keine E-Mail-Adresse"),
        0
    );
    s.click("Save 0");
    assert_eq!(s.ui().page.sent, "Ada Bo Ada ");
}

#[test]
fn a_field_in_the_popup_of_a_row_counts_while_it_shows() {
    let mut s = screen();
    s.click("Edit 2");
    s.click("Phone");
    s.type_text("a");
    s.press(NamedKey::Backspace);
    assert_eq!(count(&s, "This is needed"), 1);
    s.press(NamedKey::Escape);
    s.click("Save 2");
    assert_eq!(s.ui().page.sent, "Grace ");
}

#[test]
fn a_form_has_the_fields_of_a_list_in_it() {
    let mut s = screen();
    s.click("Save team 0");
    assert_eq!(s.ui().page.sent, "team 0 ");
    s.click("Save team 1");
    assert_eq!(count(&s, "This is needed"), 1);
    s.type_text("long");
    assert_eq!(s.ui().page.teams[1].tags[0].text, "long");
    assert!(s.shows("At most 3 characters"));
    s.press(NamedKey::Backspace);
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.sent, "team 0 team 1 ");
}

#[test]
fn a_form_in_a_dialog_gets_the_keyboard() {
    let mut s = screen();
    s.click("Open");
    s.click("Done");
    assert_eq!(count(&s, "This is needed"), 1, "{:?}", s.texts());
    s.type_text("Ada");
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.sent, "dialog ");
    assert!(!s.shows("In the dialog"));
}

#[test]
fn the_kit_speaks_another_language() {
    let mut s = screen();
    assert!(s.shows("Cancel, Tu"));
    s.click("Send all");
    assert!(s.shows("This is needed"));
    s.click("French");
    assert!(
        s.shows("Annuler, Tu") && s.shows("À remplir"),
        "{:?}",
        s.texts()
    );
    assert!(!s.shows("This is needed"));
    s.ui_mut().page.seats = 0.0;
    s.update();
    s.click("Send all");
    assert!(s.shows("Mindestens 2"), "still from the <style>");
}

#[test]
fn a_language_ends_with_its_test() {
    // The one above has set it on this thread, maybe.
    drop(screen());
    assert!(screen().shows("Cancel, Tu"));
}

#[test]
fn files_have_rules() {
    let here = |name: &str| format!("{}/{name}", env!("CARGO_MANIFEST_DIR"));
    let mut s = screen();
    s.click("Send files");
    assert!(s.shows("Add a photo") && s.shows("This is needed"));
    assert_eq!(s.ui().page.sent, "");
    s.drop_files("Photo", [here("Cargo.toml")]);
    assert!(!s.shows("Add a photo"));
    s.drop_files("Papers", [here("build.rs")]);
    assert!(s.shows("Pick at least 2") && !s.shows("This is needed"));
    s.drop_files("Papers", [here("Cargo.toml")]);
    assert!(!s.shows("Pick at least 2"));
    s.click("Send files");
    assert_eq!(s.ui().page.sent, "files");
    // It says so by itself once one is taken away.
    s.reader_press(&format!("Remove {}", here("build.rs")));
    assert!(s.shows("Pick at least 2"));
}
