//! `ruvi::Background`: work on another thread, and its result in a store.

use ruvi::testing::Screen;

ruvi::include_ui!("background");

#[test]
fn results_come_back_to_the_store() {
    let mut s = Screen::new(UiState::new());
    s.click("Search");
    assert!(s.shows("Searching"), "the page goes on meanwhile");
    s.settle();
    assert!(s.shows("42") && !s.shows("Searching"), "{:?}", s.texts());
    s.click("Fail");
    s.settle();
    assert!(s.shows("Failed: offline"));
}

#[test]
fn a_sender_sends_many() {
    let mut s = Screen::new(UiState::new());
    s.click("Count");
    s.settle();
    assert_eq!(s.ui().jobs.steps, 5);
    assert!(s.shows("counted"));
}

#[test]
fn each_component_gets_its_own() {
    let mut s = Screen::new(UiState::new());
    s.click("Left 0");
    s.settle();
    s.click("Left 1");
    s.settle();
    assert!(s.shows("Left 2") && s.shows("Right 0"), "{:?}", s.texts());
}

#[test]
fn a_test_says_what_a_file_dialog_answers() {
    let mut s = Screen::new(UiState::new());
    s.choose_files(["/a.txt", "/b.md"]);
    s.click("Choose");
    s.settle();
    assert!(s.shows(r#"["/a.txt", "/b.md"]"#), "{:?}", s.texts());
    s.click("Choose");
    s.settle();
    assert!(s.shows("[]"), "nothing was said, so it is cancelled");
    assert_eq!(s.ui().jobs.steps, 2);
}
