//! The whole app, used the way a user would.

use __CRATE__::ui;
use rui::testing::Screen;

#[test]
fn adds_and_finishes_todos() {
    let mut s = Screen::new(ui::UiState::new());
    assert!(s.shows("Nothing to do"));
    s.check(); // nothing cut off, unreadable or out of reach

    s.click("What needs doing?");
    s.type_text("Write tests");
    s.press(rui::NamedKey::Enter);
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
