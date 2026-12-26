//! `<layout>` with drawers and parts that move, and what sticks to its page:
//! `ui/kit/layout/layout.rui`.

use crate::drawn;
use ruvi::testing::Screen;
use ruvi::NamedKey;

mod ui {
    ruvi::include_ui!("layout");
}

type Page = Screen<ui::UiState>;

fn at(kind: &str, width: f32) -> Page {
    let mut view = ui::UiState::new();
    view.page.kind = kind.into();
    Screen::with_size(view, width, 600.0)
}

/// Where the part `id` of the layout shown is drawn.
fn find(s: &Page, id: &str) -> Option<[f32; 4]> {
    // A drawer's are there twice: beside the page and over it.
    let id = format!("{}_{id}", s.ui().page.kind);
    let all = drawn(s, &id)
        .into_iter()
        .chain(drawn(s, &format!("{id}_2")));
    all.into_iter().find(|r| r[3] > 0.0)
}

#[track_caller]
fn part(s: &Page, id: &str) -> [f32; 4] {
    find(s, id).unwrap_or_else(|| panic!("{id} doesn't show"))
}

fn scroll(s: &mut Page, by: f32) {
    let [x, _, w, _] = part(s, "body");
    s.point_at(x + w / 2.0, 300.0);
    s.wheel(by);
    s.wait(1.0);
}

/// From the left to the right side of the page's content.
fn page(s: &Page) -> (f32, f32) {
    let [x, _, w, _] = part(s, "body");
    (x, x + w)
}

#[test]
fn drawers_go_with_a_finger() {
    let mut s = at("both", 700.0);
    let swipe = |s: &mut Page, from: f32, to: f32| {
        s.swipe((from, 300.0), (to, 300.0));
        s.wait(1.0);
        s.update();
    };
    s.ui_mut().page.left = false;
    s.ui_mut().page.right = false;
    s.update();
    swipe(&mut s, 5.0, 180.0);
    assert!(s.ui().page.left && find(&s, "left").is_some());
    // The other one can't be pulled in under it.
    swipe(&mut s, 697.0, 500.0);
    assert!(!s.ui().page.right);
    assert!(!s.ui().page.left, "that way is out for this one");
    swipe(&mut s, 697.0, 500.0);
    assert!(s.ui().page.right);
    swipe(&mut s, 500.0, 690.0);
    assert!(!s.ui().page.right);
    // If the app wants that.
    s.ui_mut().page.stiff = true;
    s.update();
    swipe(&mut s, 5.0, 180.0);
    assert!(!s.ui().page.left);
    s.ui_mut().page.left = true;
    s.update();
    swipe(&mut s, 180.0, 5.0);
    assert!(s.ui().page.left);
    // Beside the page it is only opened by the app.
    let mut s = at("both", 1200.0);
    s.ui_mut().page.left = false;
    s.update();
    swipe(&mut s, 5.0, 180.0);
    assert!(!s.ui().page.left);
}

#[test]
fn two_drawers_at_once() {
    let mut s = at("both", 1200.0);
    assert_eq!(page(&s), (200.0, 950.0));
    assert_eq!(part(&s, "head"), [0.0, 0.0, 1200.0, 48.0]);
    assert_eq!(part(&s, "foot"), [0.0, 568.0, 1200.0, 32.0]);
    // In 8 pixels of space, under the header and its line.
    assert_eq!(part(&s, "left")[..2], [8.0, 57.0]);
    assert_eq!(part(&s, "right")[..2], [958.0, 57.0]);
    s.ui_mut().page.left = false;
    s.update();
    assert_eq!(page(&s), (0.0, 950.0));
    assert!(find(&s, "left").is_none());
    s.ui_mut().page.right = false;
    s.update();
    assert_eq!(page(&s), (0.0, 1200.0));
}

#[test]
fn each_drawer_has_its_breakpoint() {
    let mut s = at("both", 1200.0);
    s.resize(1100.0, 600.0);
    assert_eq!(page(&s), (200.0, 1100.0), "the right one closed");
    assert!(s.ui().page.left && !s.ui().page.right);
    s.resize(1000.0, 600.0);
    assert_eq!(page(&s), (0.0, 1000.0));
    assert!(!s.ui().page.left);
    s.resize(1200.0, 600.0);
    assert_eq!(page(&s), (200.0, 950.0), "both are back");
    // One that was closed stays closed.
    s.ui_mut().page.right = false;
    s.update();
    s.resize(500.0, 600.0);
    s.resize(1200.0, 600.0);
    assert!(s.ui().page.left && !s.ui().page.right);
    // It starts as it should be, without a frame of something else.
    let s = at("both", 400.0);
    assert!(find(&s, "left").is_none() && !s.ui().page.left);
    assert_eq!(page(&s), (0.0, 400.0));
}

#[test]
fn a_narrow_window_opens_them_over_the_page() {
    let mut s = at("both", 400.0);
    s.ui_mut().page.left = true;
    s.update();
    s.wait(1.0);
    assert_eq!(page(&s), (0.0, 400.0), "the page stays");
    assert_eq!(part(&s, "left")[..2], [8.0, 8.0], "over the header too");
    assert!(s.read_out().contains("dialog"), "{}", s.read_out());
    s.click("Left");
    assert_eq!(s.ui().page.up, 1);
    assert!(!s.ui().page.left, "the slot's `over` tells it to");
    s.ui_mut().page.left = true;
    s.update();
    s.press(NamedKey::Escape);
    assert!(!s.ui().page.left);
    s.ui_mut().page.right = true;
    s.update();
    s.click_at(20.0, 300.0);
    assert!(!s.ui().page.right, "a click beside it");
}

#[test]
fn mini_shows_a_strip_and_opens_under_the_pointer() {
    let mut s = at("both", 1200.0);
    s.ui_mut().page.mini = true;
    s.update();
    s.wait(1.0);
    assert_eq!(page(&s), (57.0, 1200.0 - 57.0));
    let strip = |s: &Page, w: f32| {
        s.drawn()
            .iter()
            .any(|b| b.rect[0] == 0.0 && (b.rect[2] - w).abs() < 0.5 && b.rect[3] > 400.0)
    };
    assert!(strip(&s, 57.0) && s.shows("small"));
    s.click("Left");
    assert!(s.ui().page.left, "it isn't over the page");
    s.point_at(20.0, 300.0);
    s.wait(1.0);
    assert!(strip(&s, 200.0) && !s.shows("small"), "all of it");
    assert_eq!(page(&s).0, 57.0, "over the page, which stays");
    s.point_at(150.0, 300.0);
    s.wait(1.0);
    assert!(strip(&s, 200.0), "still on it");
    s.point_at(600.0, 300.0);
    s.wait(1.0);
    assert!(strip(&s, 57.0));
}

#[test]
fn mini_with_content_of_its_own() {
    let s = at("mini", 1200.0);
    assert!(find(&s, "left").is_none() && find(&s, "right").is_none());
    let small = part(&s, "small");
    assert_eq!(small[0], 10.0, "in the middle of 40");
    assert_eq!(page(&s), (40.0, 1200.0), "the right one takes no room");
    assert_eq!(part(&s, "little")[0], 1160.0 + 10.0);
    let mut s = s;
    let said = s.read_out();
    assert!(said.contains("Pages") && said.contains("Notes"), "{said}");
}

#[test]
fn the_header_goes_and_comes_back() {
    let mut s = at("reveal", 1200.0);
    let y = |s: &Page, id: &str| part(s, id)[1];
    assert_eq!(
        (y(&s, "head"), y(&s, "body"), y(&s, "foot")),
        (0.0, 48.0, 568.0)
    );
    assert_eq!((y(&s, "top"), y(&s, "low")), (53.0, 568.0 - 25.0));
    assert_eq!(y(&s, "left"), 48.0 + 8.0);
    scroll(&mut s, 120.0);
    assert_eq!(y(&s, "head"), 0.0, "not yet");
    scroll(&mut s, 400.0);
    assert_eq!((y(&s, "head"), y(&s, "foot")), (-48.0, 600.0));
    assert_eq!(s.ui().page.shown, "away");
    assert_eq!((y(&s, "top"), y(&s, "low")), (5.0, 575.0), "they follow");
    assert_eq!(y(&s, "left"), 8.0, "the drawer has the room");
    scroll(&mut s, -20.0);
    assert_eq!((y(&s, "head"), y(&s, "foot")), (0.0, 568.0));
    assert_eq!(s.ui().page.shown, "back");
    assert_eq!(y(&s, "left"), 56.0);
    // At its end the page isn't under the footer.
    // Its texts are cut off where the layout ends, not further up.
    let texts = s.labels().iter().filter(|t| t.text == "Body");
    let clip = texts.filter_map(|t| t.clip).find(|c| c.w > 0.0);
    let clip = clip.expect("a text of the page");
    assert_eq!((clip.y, clip.h), (0.0, 600.0));
    scroll(&mut s, 5000.0);
    let [_, y0, _, h] = part(&s, "body");
    assert!((y0 + h - 568.0).abs() < 1.0, "{y0} {h}");
    assert_eq!(y(&s, "foot"), 568.0, "and it is back there");
}

#[test]
fn drawers_can_have_the_corners() {
    let mut s = at("corners", 1300.0);
    assert_eq!(part(&s, "head"), [200.0, 0.0, 850.0, 48.0], "between them");
    assert_eq!(part(&s, "left")[1], 8.0);
    assert_eq!(part(&s, "right")[1], 8.0);
    assert_eq!(
        part(&s, "foot"),
        [200.0, 568.0, 1100.0, 32.0],
        "the right corner is its own"
    );
    assert_eq!(page(&s), (200.0, 1050.0));
    scroll(&mut s, 700.0);
    assert_eq!(part(&s, "right")[1], 8.0);
    assert_eq!(part(&s, "body")[1], 48.0 - 700.0);
    assert_eq!(part(&s, "head")[1], 0.0);
}

#[test]
fn small_letters_move_with_the_page() {
    let mut s = at("moves", 1300.0);
    let y = |s: &Page, id: &str| part(s, id)[1];
    assert_eq!(part(&s, "head"), [0.0, 0.0, 1300.0, 48.0]);
    assert_eq!(page(&s), (200.0, 1050.0));
    assert_eq!((y(&s, "left"), y(&s, "right")), (56.0, 56.0));
    assert_eq!(y(&s, "top"), 53.0);
    assert_eq!(
        part(&s, "top")[0],
        1050.0 - 10.0 - 20.0,
        "beside the drawer"
    );
    scroll(&mut s, 30.0);
    assert_eq!((y(&s, "head"), y(&s, "left")), (-30.0, 26.0));
    assert_eq!(y(&s, "right"), 26.0, "it grows into the header's place");
    assert_eq!(y(&s, "top"), 23.0);
    scroll(&mut s, 300.0);
    assert_eq!((y(&s, "right"), y(&s, "top")), (8.0, 5.0));
    assert_eq!(y(&s, "left"), 56.0 - 330.0);
    assert_eq!(part(&s, "low")[..2], [200.0, 580.0]);
    scroll(&mut s, 5000.0);
    assert_eq!(
        part(&s, "foot"),
        [200.0, 568.0, 1100.0, 32.0],
        "the end, and its left corner"
    );
    assert_eq!(y(&s, "low"), 548.0, "over the footer");
}

#[test]
fn over_the_page_on_purpose() {
    let mut s = at("over", 1200.0);
    assert_eq!(page(&s), (0.0, 1200.0));
    // `mobile` is always a dialog.
    assert!(find(&s, "right").is_some());
    s.press(NamedKey::Escape);
    assert!(!s.ui().page.right && s.ui().page.left);
    s.click("Left");
    assert_eq!(s.ui().page.up, 1, "over the page, it takes its clicks");
    s.click_at(150.0, 400.0);
    assert_eq!(s.ui().page.up, 1, "where it is empty too");
    s.press(NamedKey::Escape);
    assert!(!s.ui().page.left, "Esc");
    s.click_at(150.0, 400.0);
    assert_eq!(s.ui().page.up, 101);
    s.ui_mut().page.left = true;
    s.update();
    s.resize(320.0, 600.0);
    assert!(
        s.ui().page.left && find(&s, "left").is_some(),
        "`desktop` never closes it"
    );
}

#[test]
fn in_something_else() {
    let mut s = at("inside", 1200.0);
    let [x, y, w, h] = part(&s, "card");
    assert_eq!((w, h), (500.0, 320.0));
    assert!(!s.ui().page.left, "its own width counts, not the window's");
    assert_eq!(page(&s), (x, x + 500.0));
    scroll(&mut s, 3000.0);
    let body = part(&s, "body");
    assert!((body[1] + body[3] - (y + h)).abs() < 1.0);
    s.ui_mut().page.left = true;
    s.update();
    s.press(NamedKey::Escape);
    assert!(s.ui().page.left, "persistent");
}

#[test]
fn the_older_slot_can_have_the_new_props() {
    let s = at("old", 1200.0);
    assert_eq!(page(&s), (0.0, 900.0));
    assert_eq!(part(&s, "right")[0], 908.0);
}

#[test]
fn they_have_no_issues() {
    let kinds = [
        "both", "reveal", "corners", "moves", "over", "mini", "inside", "old",
    ];
    for kind in kinds {
        for width in [1200.0, 800.0, 320.0] {
            let mut s = at(kind, width);
            let mut all = s.issues();
            // The card is as wide as it is.
            all.retain(|i| kind != "inside" || format!("{:?}", i.kind) != "OffWindow");
            assert!(all.is_empty(), "{kind} {width}: {all:?}");
        }
        at(kind, 700.0).monkey(7, 200);
    }
}
