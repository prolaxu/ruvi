//! Each component on a test page of its own (tests/ui/<component>.rui),
//! clicked and read the way a user would.

use ruvi::testing::Screen;

mod todo_item {
    ruvi::include_ui!("todo-item");
}

#[test]
fn todo_item_sends_toggle() {
    let mut s = Screen::new(todo_item::UiState::new());
    assert!(s.shows("Buy milk"));
    s.click("Buy milk");
    assert_eq!(s.ui().events.toggled, 1);
}
