//! The notes app, used the way a user would, on a database of its own.

use notes::ui;
use ruvi::testing::Screen;
use ruvi::NamedKey;

#[test]
fn write_search_and_delete_notes() {
    let db = std::env::temp_dir().join(format!("ruvi-notes-test-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&db);
    std::env::set_var("NOTES_DB", &db);

    let mut s = Screen::new(ui::UiState::new());
    assert!(s.shows("No notes yet") && s.shows("New note"));
    s.check();

    // The title has the keyboard from the start; Tab moves to the body.
    s.type_text("Groceries");
    assert!(s.shows("Groceries"), "the field shows what was typed");
    s.press(NamedKey::Tab);
    s.type_text("milk, eggs");
    s.press(NamedKey::Enter);
    assert!(s.shows("Saved.") && s.shows("Edit note"), "{:?}", s.texts());
    assert!(s.ui().notes.all[0].selected);

    // A second note, then search narrows the list as you type.
    s.click_nth("New note", 0);
    s.click("What is it about?");
    s.type_text("Ideas");
    s.click("Save");
    assert_eq!(s.ui().notes.all.len(), 2);
    s.click("Search");
    s.type_text("milk");
    assert_eq!(s.ui().notes.all.len(), 1);
    assert_eq!(s.ui().notes.all[0].title, "Groceries");
    s.press(NamedKey::Backspace);
    assert_eq!(s.ui().notes.query, "mil");

    // Open it from the list and delete it.
    s.click("Groceries");
    s.check();
    assert_eq!(s.ui().notes.title, "Groceries");
    s.click("Delete");
    assert!(s.shows("Deleted."));
    assert_eq!(s.ui().notes.total, 1);

    // An empty title is refused with a message.
    s.click("Save");
    assert!(s.shows("Give the note a title first."));

    // However many there are, the list has them all.
    let store = notes::db::Db::open(&db.to_string_lossy()).expect("opens");
    for n in 0..600 {
        store.create(&format!("Note {n}"), "").expect("saved");
    }
    s.ui_mut().notes.query.clear();
    s.click("New note");
    assert_eq!(s.ui().notes.all.len(), 601);
    assert!(s.shows("Note 599") && !s.shows("Note 0"));
    s.check();
    let _ = std::fs::remove_file(&db);
}
