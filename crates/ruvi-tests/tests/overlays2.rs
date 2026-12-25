//! Where overlays go, and what has the keyboard while one is open.

use ruvi::testing::Screen;
use ruvi::{NamedKey, View};

mod ui {
    ruvi::include_ui!("overlays2");
}

type Page = Screen<ui::UiState>;

fn screen() -> Page {
    Screen::new(ui::UiState::new())
}

/// A page as `open` leaves it.
fn with(open: impl Fn(&mut ui::Page)) -> Page {
    let mut s = screen();
    open(&mut s.ui_mut().page);
    s.update();
    s
}

/// The box with this id, as laid out.
fn rect(s: &Page, id: &str) -> [f32; 4] {
    let ids = s.ui().meta().box_ids;
    let i = ids.iter().position(|b| *b == Some(id)).expect(id);
    s.ui().boxes()[i].rect
}

#[test]
fn every_corner() {
    let s = with(|p| (p.top_left, p.bottom_left, p.first) = (true, true, true));
    assert_eq!(rect(&s, "tl"), [16.0, 16.0, 80.0, 40.0]);
    assert_eq!(rect(&s, "bl"), [16.0, 744.0, 80.0, 40.0]);
    assert_eq!(rect(&s, "one"), [904.0, 16.0, 80.0, 40.0]);
}

#[test]
fn messages_at_one_place_go_under_each_other() {
    let mut s = with(|p| (p.first, p.second) = (true, true));
    assert_eq!((rect(&s, "one")[1], rect(&s, "two")[1]), (16.0, 64.0));
    s.ui_mut().page.first = false;
    s.update();
    assert_eq!(rect(&s, "two")[1], 16.0, "it moves up");
    // Without room for both, the later one covers the other.
    s.ui_mut().page.first = true;
    s.resize(1000.0, 170.0);
    assert_eq!(rect(&s, "two")[1], 16.0);
}

#[test]
fn an_anchored_one_lines_up_with_its_parent() {
    let mut s = with(|p| p.start = true);
    let [x, y, w, h] = rect(&s, "spot");
    assert_eq!(rect(&s, "at_start")[..2], [x, y + h + 6.0]);
    type Case = (fn(&mut ui::Page) -> &mut bool, &'static str, [f32; 2]);
    let cases: [Case; 6] = [
        (
            |p| &mut p.center,
            "at_center",
            [x + (w - 80.0) / 2.0, y + h + 6.0],
        ),
        (|p| &mut p.end, "at_end", [x + w - 80.0, y + h + 6.0]),
        (|p| &mut p.far, "at_far", [x, y + h + 20.0]),
        (|p| &mut p.fit, "at_fit", [x, y + h + 6.0]),
        (|p| &mut p.right, "at_right", [x + w + 6.0, y]),
        // No room on the left: on the right.
        (|p| &mut p.left, "at_left", [x + w + 6.0, y]),
    ];
    s.ui_mut().page.start = false;
    for (open, id, at) in cases {
        *open(&mut s.ui_mut().page) = true;
        s.update();
        assert_eq!(rect(&s, id)[..2], at, "{id}");
        if id == "at_fit" {
            assert_eq!(rect(&s, id)[2], w, "as wide as its parent");
        }
        *open(&mut s.ui_mut().page) = false;
        s.update();
    }
}

#[test]
fn beside_its_parent_it_stays_in_the_window() {
    let s = with(|p| p.edge = true);
    let [x, _, _, _] = rect(&s, "corner");
    let [ex, ey, ew, _] = rect(&s, "at_edge");
    assert_eq!(ex + ew, x - 6.0, "on the other side");
    assert_eq!(ey, 8.0, "and not above the window");
}

#[test]
fn fixed_flags_can_be_false() {
    let mut s = with(|p| p.plain = true);
    s.press(NamedKey::ArrowLeft);
    assert_eq!(s.ui().page.hits, 5, "it hears keys before it has the focus");
    s.click("Pl");
    assert_eq!(s.ui().page.hits, 6);
    assert!(s.ui().page.plain, "not auto-close");
    s.click_at(20.0, 780.0);
    assert!(!s.ui().page.plain, "nor passive");
}

#[test]
fn home_end_and_letters_move_in_a_menu() {
    let mut s = screen();
    s.click("More");
    s.press(NamedKey::End);
    s.press(NamedKey::Home);
    s.press(NamedKey::ArrowDown);
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.hits, 1, "Remove");

    // "s" is Share, "se" is Send, and "o" is off.
    s.click("More");
    s.type_text("s");
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.hits, 11);
    s.click("More");
    s.type_text("se");
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.hits, 1011, "Send");
    assert!(!s.ui().page.menu);
    s.click("More");
    s.type_text("o");
    s.press(NamedKey::Enter);
    assert!(s.ui().page.menu, "nothing had the focus");

    // The same letter goes on to the next, and so does one after a while.
    s.type_text("rr");
    s.wait(2.0);
    s.wait(2.0);
    s.type_text("s");
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.hits, 1021);
}

/// Whether the row `name` is in the part of the list that is in sight, as
/// it is drawn: the layout knows nothing of scrolling.
fn inside(s: &Page, name: &str) -> bool {
    let text = s.labels().iter().find(|t| t.text == name);
    let list = s.drawn().iter().find(|b| b.rect[3] == 384.0);
    let (text, list) = (text.expect("a row"), list.expect("the list"));
    text.y >= list.rect[1] && text.y < list.rect[1] + list.rect[3]
}

#[test]
fn a_long_list_opens_at_what_is_picked() {
    let mut s = screen();
    s.click("Rows");
    assert!(inside(&s, "n70") && !inside(&s, "n0"));
    s.press(NamedKey::ArrowDown);
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.row, "n71");
    s.click("Rows");
    s.press(NamedKey::End);
    assert!(inside(&s, "n119"));
    s.type_text("n3");
    assert!(inside(&s, "n3") && !inside(&s, "n119"));
    s.press(NamedKey::Escape);
    s.ui_mut().page.row.clear();
    s.update();
    s.click("Rows");
    assert!(inside(&s, "n0"), "it starts at the top again");
}

#[test]
fn a_dialog_takes_the_keyboard_and_gives_it_back() {
    let mut s = screen();
    s.click("Note");
    s.type_text("a");
    s.press(NamedKey::Enter);
    assert!(s.shows("Sure?"));
    s.type_text("b");
    assert_eq!(s.ui().page.note, "a", "not to the field under it");
    s.press(NamedKey::Tab);
    s.press(NamedKey::Enter);
    assert!(!s.ui().page.ask, "Cancel was the first");
    s.type_text("c");
    assert_eq!(s.ui().page.note, "ac");
}

#[test]
fn a_field_in_a_dialog_can_have_the_keyboard_at_once() {
    let mut s = screen();
    s.type_text("x");
    assert_eq!(s.ui().page.name, "", "not while it is closed");
    for name in ["a", "ab"] {
        s.click("More");
        s.click("Rename");
        s.type_text(&name[name.len() - 1..]);
        assert_eq!(s.ui().page.name, name);
        s.press(NamedKey::Escape);
        assert!(!s.ui().page.form);
    }
}

#[test]
fn the_focus_goes_back_through_what_was_stacked() {
    let mut s = screen();
    // More, by keyboard; then Rename, which opens the dialog.
    s.click("More");
    s.press(NamedKey::Escape);
    s.press(NamedKey::Tab);
    s.press_with(ruvi::ModifiersState::SHIFT, ruvi::Key::Named(NamedKey::Tab));
    s.press(NamedKey::Enter);
    assert!(s.ui().page.menu, "it is on More");
    s.press(NamedKey::ArrowDown);
    s.press(NamedKey::Enter);
    assert!(s.ui().page.form && !s.ui().page.menu);
    s.press(NamedKey::Tab);
    s.press(NamedKey::Enter);
    assert!(s.ui().page.again, "a dialog over the dialog");
    s.press(NamedKey::Tab);
    s.press(NamedKey::Enter);
    assert!(!s.ui().page.again && s.ui().page.form);
    s.press(NamedKey::Enter);
    assert!(s.ui().page.again, "back on Deeper");
    s.press(NamedKey::Escape);
    s.press(NamedKey::Escape);
    assert!(!s.ui().page.form);
    s.press(NamedKey::Enter);
    assert!(s.ui().page.menu, "back on More");
}

#[test]
fn holds_against_random_use() {
    for seed in 0..4 {
        screen().monkey(seed, 300);
    }
    screen().check();
}
