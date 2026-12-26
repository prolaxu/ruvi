//! `@drop-files` and `@drag-files`, without the kit's fields.

use ruvi::testing::Screen;

ruvi::include_ui!("dropped-files");

fn screen() -> Screen<UiState> {
    let mut ui = UiState::default();
    ui.page.init();
    Screen::new(ui)
}

fn albums(s: &Screen<UiState>) -> Vec<&str> {
    s.ui()
        .page
        .albums
        .iter()
        .map(|a| a.files.as_str())
        .collect()
}

#[test]
fn files_go_to_the_only_place_for_them() {
    let mut s = screen();
    s.check();
    s.hold_files(true);
    assert!(s.ui().page.over);
    s.hold_files(false);
    assert!(!s.ui().page.over);
    // Nobody says where they are dropped, so this is all the same.
    s.drop_files("Nowhere", ["/a b/ö.png", "/c.txt"]);
    assert_eq!(s.ui().page.all, "/a b/ö.png\n/c.txt");
    assert!(!s.ui().page.over, "and they are held no more");
    // Text couldn't tell this one from two.
    s.drop_files("Nowhere", ["/one\ntwo", "/three"]);
    assert_eq!(s.ui().page.all, "/three");
    s.drop_files("Nowhere", ["/one\ntwo"]);
    assert_eq!(s.ui().page.all, "/three", "nothing is left of it");
    // Not where it is disabled.
    s.ui_mut().page.shut = true;
    s.update();
    s.hold_files(true);
    assert!(!s.ui().page.over);
    s.drop_files("Anywhere", ["/four"]);
    assert_eq!(s.ui().page.all, "/three");
}

#[test]
fn files_go_to_what_the_pointer_is_found_on() {
    let mut s = screen();
    s.ui_mut().page.rows = true;
    s.update();
    s.check();
    s.drop_files("Hills", ["/a.png"]);
    assert_eq!(albums(&s), ["", "/a.png", ""]);
    assert_eq!(s.ui().page.all, "", "the innermost gets them");
    s.drop_files("Around", ["/b.png"]);
    assert_eq!(
        (s.ui().page.all.as_str(), albums(&s)[1]),
        ("/b.png", "/a.png")
    );
    s.drop_files("Nowhere", ["/c.png"]);
    assert_eq!(
        (s.ui().page.all.as_str(), albums(&s)[1]),
        ("/b.png", "/a.png")
    );
    // All of them could be it.
    s.hold_files(true);
    assert!(s.ui().page.albums.iter().all(|a| a.over));
    s.hold_files(false);
    assert!(s.ui().page.albums.iter().all(|a| !a.over));
}

#[test]
fn files_go_to_the_dialog_in_front() {
    let mut s = screen();
    s.ui_mut().page.asking = true;
    s.update();
    s.settle();
    let here = concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml");
    s.drop_files("In a dialog", [here]);
    assert_eq!(
        (s.ui().page.all.as_str(), s.ui().page.inner.as_str()),
        ("", here)
    );
    assert!(s.shows("Cargo.toml"));
}

#[test]
fn a_dialog_can_answer_a_drop_place() {
    let mut s = screen();
    s.choose_files(["/a.png", "/b.png"]);
    s.click("Choose");
    assert_eq!(s.ui().page.all, "", "not yet");
    s.settle();
    assert_eq!(
        s.ui().page.all,
        "/a.png\n/b.png",
        "that of the box around it"
    );
    s.click("Choose");
    s.settle();
    assert_eq!(s.ui().page.all, "/a.png\n/b.png", "cancelled");
    // In a row: its own, also by keyboard.
    s.ui_mut().page.rows = true;
    s.update();
    s.choose_files(["/c.png"]);
    s.click("Hills");
    s.settle();
    assert_eq!(albums(&s), ["", "/c.png", ""]);
    s.choose_files(["/d.png"]);
    s.press(ruvi::NamedKey::Tab);
    s.press(ruvi::NamedKey::Enter);
    s.settle();
    assert_eq!(albums(&s), ["", "/c.png", "/d.png"]);
}

#[test]
fn files_and_the_monkey() {
    let mut s = screen();
    s.ui_mut().page.rows = true;
    s.monkey(7, 300);
}
