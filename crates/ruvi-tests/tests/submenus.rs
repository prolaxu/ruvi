//! `<overlay submenu>`: a menu in an item of a menu.

use ruvi::testing::Screen;
use ruvi::NamedKey;

mod ui {
    ruvi::include_ui!("submenus");
}

type Page = Screen<ui::UiState>;

fn screen() -> Page {
    Screen::with_size(ui::UiState::new(), 800.0, 600.0)
}

fn at(s: &Page, text: &str) -> (f32, f32) {
    let r = s
        .place_of(text)
        .unwrap_or_else(|| panic!("{text}: {:?}", s.texts()));
    (r.x + 5.0, r.y + 5.0)
}

fn point(s: &mut Page, text: &str) {
    let (x, y) = at(s, text);
    s.point_at(x, y);
}

/// The name of what has the keyboard.
fn focused(s: &mut Page) -> String {
    let all = s.read_out();
    let line = all.lines().find(|l| l.contains("focused"));
    line.and_then(|l| l.split('"').nth(1))
        .unwrap_or_default()
        .into()
}

fn done(s: &Page) -> Vec<&str> {
    s.ui().page.done.iter().map(String::as_str).collect()
}

#[test]
fn opens_when_the_pointer_rests() {
    let mut s = screen();
    s.click("File");
    point(&mut s, "Share");
    s.wait(0.1);
    assert!(!s.shows("By mail"), "not at once");
    s.wait(0.2);
    assert!(s.shows("By mail"));
    let (item, menu) = (at(&s, "Share"), at(&s, "By mail"));
    assert!(
        menu.0 > item.0 + 100.0 && (menu.1 - item.1).abs() < 12.0,
        "beside it"
    );
    // Another's opens instead.
    point(&mut s, "Export");
    s.wait(0.3);
    assert!(s.shows("As text") && !s.shows("By mail"));
    point(&mut s, "Quit");
    s.wait(0.1);
    assert!(s.shows("As text"));
    s.wait(0.2);
    assert!(!s.shows("As text") && s.shows("Quit"), "only that one");
}

#[test]
fn it_stays_open_on_the_way_to_it() {
    let mut s = screen();
    s.click("File");
    let (x, y) = at(&s, "Share");
    s.point_at(x, y);
    s.wait(0.3);
    let to = at(&s, "By post");
    assert!(to.1 > at(&s, "Export").1, "over other items");
    for k in 1..=10 {
        let t = k as f32 / 10.0;
        s.point_at(x + (to.0 - x) * t, y + (to.1 - y) * t);
        s.wait(0.1);
        assert!(s.shows("By post") && !s.shows("As text"), "{k}");
    }
    s.click("By post");
    assert_eq!(done(&s), ["post"]);
    assert!(!s.shows("By mail") && !s.shows("Quit"), "all of them close");
    s.click("File");
    assert!(!s.shows("By mail"), "and it isn't open the next time");
}

#[test]
fn with_a_click_or_a_finger() {
    let mut s = screen();
    for tap in [false, true] {
        let press = |s: &mut Page, what: &str| match tap {
            true => s.tap(what),
            false => s.click(what),
        };
        press(&mut s, "File");
        press(&mut s, "Share");
        assert!(s.shows("By mail") && s.shows("Quit"));
        press(&mut s, "Export");
        assert!(s.shows("As text") && !s.shows("By mail"));
        press(&mut s, "Share");
        press(&mut s, "Other");
        press(&mut s, "Deep");
        assert_eq!(done(&s), ["deep"]);
        assert!(!s.shows("Quit") && !s.shows("Deep"));
        // An item of the menu under it.
        press(&mut s, "File");
        press(&mut s, "Share");
        press(&mut s, "New");
        assert_eq!(done(&s), ["deep", "new"]);
        assert!(!s.shows("Quit"));
        // And beside all of them.
        press(&mut s, "File");
        press(&mut s, "Share");
        s.click_at(790.0, 590.0);
        assert!(!s.shows("Quit") && !s.shows("By mail"));
        s.ui_mut().page.done.clear();
    }
}

#[test]
fn with_the_keyboard() {
    let mut s = screen();
    s.click("File");
    s.press(NamedKey::ArrowDown);
    s.press(NamedKey::ArrowDown);
    s.press(NamedKey::ArrowRight);
    assert_eq!(focused(&mut s), "By mail");
    s.press(NamedKey::ArrowDown);
    s.press(NamedKey::Enter);
    assert_eq!(focused(&mut s), "Deep");
    s.press(NamedKey::ArrowLeft);
    assert_eq!(focused(&mut s), "Other");
    s.press(NamedKey::ArrowDown);
    s.press(NamedKey::ArrowDown);
    assert_eq!(focused(&mut s), "By mail", "round in its own menu");
    s.press(NamedKey::Escape);
    assert_eq!(focused(&mut s), "Share");
    assert!(!s.shows("By mail"));
    s.press(NamedKey::End);
    assert_eq!(focused(&mut s), "Quit");
    s.press(NamedKey::ArrowRight);
    s.press(NamedKey::ArrowLeft);
    assert!(
        s.shows("Quit"),
        "nothing to open, and nothing to go back from"
    );
    s.press(NamedKey::ArrowUp);
    s.press(NamedKey::ArrowRight);
    s.press(NamedKey::Enter);
    assert_eq!(done(&s), ["tomorrow"]);
}

#[test]
fn a_menu_that_stays_keeps_its_submenu_too() {
    let mut s = screen();
    s.click("View");
    s.click("Show");
    s.click("Lines");
    s.click("Lines");
    assert_eq!(done(&s), ["lines", "lines"]);
    assert!(s.shows("Lines") && s.shows("Wrap"));
    s.press(NamedKey::ArrowLeft);
    s.press(NamedKey::ArrowDown);
    assert_eq!(focused(&mut s), "Wrap", "arrows");
    s.press(NamedKey::ArrowUp);
    s.press(NamedKey::ArrowRight);
    s.click_at(790.0, 590.0);
    assert!(!s.shows("Lines") && !s.shows("Wrap"));
}

#[test]
fn in_the_rows_of_a_list() {
    let mut s = screen();
    for (row, want) in [("Two", "up Two"), ("Three", "up Three")] {
        s.click(row);
        point(&mut s, "Move");
        s.wait(0.3);
        s.click("Up");
        assert_eq!(done(&s).last(), Some(&want));
        assert!(!s.shows("Move"));
    }
}

#[test]
fn disabled_ones_stay_shut() {
    let mut s = screen();
    s.ui_mut().page.off = true;
    s.click("File");
    point(&mut s, "Later");
    s.wait(1.0);
    s.click("Later");
    assert!(!s.shows("Tomorrow"));
}

#[test]
fn where_there_is_room() {
    let mut s = screen();
    s.right_click("Right");
    s.click("Paste as");
    assert!(at(&s, "Plain").0 < at(&s, "Paste as").0, "to the left");
    // On a phone neither side has room.
    let mut s = Screen::with_size(ui::UiState::new(), 320.0, 600.0);
    s.tap("File");
    s.tap("Share");
    let (item, menu) = (at(&s, "Share"), at(&s, "By mail"));
    assert!(menu.1 > item.1 + 15.0, "below it: {item:?} {menu:?}");
    s.tap("By post");
    assert_eq!(done(&s), ["post"]);
}

#[test]
fn at_random() {
    for seed in 0..6 {
        screen().monkey(seed, 200);
    }
    screen().check();
}

#[test]
fn closes_with_the_menu_of_its_row() {
    let mut s = screen();
    s.click("Two");
    s.click("Move");
    assert!(s.shows("Up"));
    // Not by a click: the app closes the menu around it.
    s.ui_mut().page.rows[1].open = false;
    s.update();
    assert!(!s.shows("Up") && !s.shows("Move"));
    s.click("Two");
    assert!(s.shows("Move") && !s.shows("Up"));
    // And another row's opens at the same time.
    s.click("Move");
    let rows = &mut s.ui_mut().page.rows;
    (rows[1].open, rows[2].open) = (false, true);
    s.update();
    assert!(s.shows("Move") && !s.shows("Up"));
    s.ui_mut().page.rows[2].open = false;
    s.update();
    s.click("Two");
    assert!(s.shows("Move") && !s.shows("Up"));
    // The row is gone with it.
    s.click("Move");
    s.ui_mut().page.rows.truncate(1);
    s.update();
    assert!(!s.shows("Move"));
}
