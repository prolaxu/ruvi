//! A `<data-table>` whose rows a server has: `ui/server.rui`.

use ruvi::testing::Screen;

mod ui {
    ruvi::include_ui!("server");
}

#[test]
fn a_late_answer_does_not_replace_a_newer_one() {
    let mut s = Screen::with_size(ui::UiState::new(), 500.0, 400.0);
    assert!(s.ui().page.loading, "asked at once");
    s.settle();
    assert!(s.shows(" 0") && s.shows("1-3 of 20"), "{:?}", s.texts());
    // The slow one is still on its way when the next is asked for.
    s.ui_mut().page.search = "slow".into();
    s.update();
    s.ui_mut().page.search = "fast".into();
    s.update();
    s.settle();
    assert!(s.shows("fast 0"), "{:?}", s.texts());
    std::thread::sleep(std::time::Duration::from_millis(150));
    s.settle();
    s.update();
    assert!(s.shows("fast 0"), "{:?}", s.texts());
    assert_eq!(s.ui().page.answers, 2);
    assert!(!s.ui().page.loading);
}

#[test]
fn nothing_is_clicked_while_it_loads() {
    let mut s = Screen::with_size(ui::UiState::new(), 500.0, 400.0);
    s.settle();
    s.reader_press("Next page");
    assert!(s.ui().page.loading);
    assert!(s.read_out().contains("\"Next page\", disabled"));
    s.settle();
    assert!(s.shows("4-6 of 20") && s.shows(" 3"), "{:?}", s.texts());
    s.check();
}
