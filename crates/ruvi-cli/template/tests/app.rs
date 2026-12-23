//! The whole app, used the way a user would.

use __CRATE__::ui;
use ruvi::testing::Screen;

#[test]
fn adds_and_finishes_todos() {
    let mut s = Screen::new(ui::UiState::new());
    assert!(s.shows("Nothing to do"));
    s.check(); // nothing cut off, unreadable or out of reach

    s.click("What needs doing?");
    s.type_text("Write tests");
    s.press(ruvi::NamedKey::Enter);
    assert!(s.shows("Write tests"), "{:?}", s.texts());
    s.check();
    assert!(!s.shows("Nothing to do"));

    s.click("Write tests");
    assert!(s.ui().todos.items[0].done);
    s.click("Clear done");
    assert!(s.ui().todos.items.is_empty());
}

#[test]
fn pages_share_the_store() {
    let mut s = Screen::new(ui::UiState::new());
    s.click("What needs doing?");
    s.type_text("Write tests");
    s.click("Add");

    s.click("About");
    assert!(s.shows("So far") && !s.shows("Write tests"));
    assert_eq!(s.count("1"), 2, "one todo, one left: {:?}", s.texts());

    s.click("Back to the list");
    assert!(s.shows("Write tests"));
}

#[test]
fn a_long_list_shows_every_todo() {
    let mut s = Screen::new(ui::UiState::new());
    for n in 0..300 {
        s.ui_mut().todos.draft = format!("Todo {n}");
        s.ui_mut().todos.add();
    }
    s.update();
    s.check();
    assert!(s.shows("Todo 0") && !s.shows("Todo 299"));
    s.hover("Todo 0");
    // Taller rows than expected make it longer as it goes.
    for _ in 0..5 {
        s.wheel(100_000.0);
    }
    assert!(s.shows("Todo 299"), "{:?}", s.texts());
}
