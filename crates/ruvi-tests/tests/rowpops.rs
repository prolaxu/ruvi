//! Popups in the rows of lists: one of each, that shows the row it is open in.

use ruvi::testing::Screen;
use ruvi::NamedKey;

mod ui {
    ruvi::include_ui!("rowpops");
}

fn page() -> Screen<ui::UiState> {
    let mut s = Screen::with_size(ui::UiState::new(), 1000.0, 900.0);
    let stop = |name: &str| ui::Stop {
        name: name.into(),
        open: false,
    };
    let trip = |name: &str| ui::Trip {
        name: name.into(),
        leaves: "2026-03-09".into(),
        to: "Rome".into(),
        menu: false,
        asks: false,
        stops: vec![stop("a"), stop("b")],
    };
    let page = &mut s.ui_mut().page;
    page.trips = vec![trip("X"), trip("Y"), trip("Z")];
    page.places = ["Rome", "Oslo"]
        .map(|name| ui::Place { name: name.into() })
        .to_vec();
    page.long = (0..500).map(|n| ui::Line { n, open: false }).collect();
    s.update();
    s
}

#[test]
fn a_menu_is_that_of_its_row() {
    let mut s = page();
    assert!(!s.shows("Copy Y"));
    s.click("menu Y");
    assert!(s.shows("Copy Y") && s.shows("Drop b of Y"));
    assert!(!s.shows("Copy X") && !s.shows("Copy Z"));
    // Under what opened it.
    let (host, menu) = (s.place_of("menu Y").unwrap(), s.place_of("Copy Y").unwrap());
    assert!(
        menu.y > host.y && menu.y - host.y < 60.0,
        "{host:?} {menu:?}"
    );
    s.check();
    s.click("Copy Y");
    assert!(s.shows("said copy Y") && !s.shows("Copy Y"));
    assert!(!s.ui().page.trips[1].menu);
}

#[test]
fn a_list_in_a_menu_knows_both_rows() {
    let mut s = page();
    s.click("menu Z");
    s.click("Drop a of Z");
    let stops = |s: &Screen<ui::UiState>, k: usize| s.ui().page.trips[k].stops.len();
    assert_eq!((stops(&s, 0), stops(&s, 1), stops(&s, 2)), (2, 2, 1));
    s.click("menu Z");
    assert!(s.shows("Drop b of Z") && !s.shows("Drop a of Z"));
    s.press(NamedKey::Escape);
    s.click("menu X");
    assert!(s.shows("Drop a of X") && s.shows("Drop b of X"));
    s.check();
}

#[test]
fn a_dialog_edits_its_row() {
    let mut s = page();
    s.click("rename Y");
    assert!(s.shows("Rename Y?"));
    s.ui_mut().focus(Some("page.trips[1].name"));
    s.update();
    s.type_text("es");
    assert_eq!(s.ui().page.trips[1].name, "Yes");
    assert!(s.shows("Rename Yes?") && s.shows("menu Yes"));
    s.check();
    s.press(NamedKey::Escape);
    s.press(NamedKey::Escape);
    assert!(!s.shows("Rename Yes?"));
    s.click("rename X");
    assert!(s.shows("Rename X?"));
}

#[test]
fn a_tooltip_tells_of_the_row_under_the_pointer() {
    let mut s = page();
    assert!(!s.shows("about X"));
    s.hover("menu X");
    assert!(s.shows("about X"), "{:?}", s.texts());
    s.hover("menu Z");
    assert!(s.shows("about Z") && !s.shows("about X"));
    let (host, tip) = (
        s.place_of("menu Z").unwrap(),
        s.place_of("about Z").unwrap(),
    );
    assert!((host.y - tip.y).abs() < 60.0, "{host:?} {tip:?}");
    s.hover("said ");
    assert!(!s.shows("about Z"));
    s.check();
}

#[test]
fn a_date_in_every_row() {
    let mut s = page();
    s.click_nth("2026-03-09", 1);
    assert!(s.shows("March 2026"), "{:?}", s.texts());
    s.check();
    s.click("17");
    assert_eq!(s.ui().page.trips[1].leaves, "2026-03-17");
    assert_eq!(s.ui().page.trips[0].leaves, "2026-03-09");
    assert!(s.shows("Y to Rome on 2026-03-17"));
}

#[test]
fn a_select_in_every_row() {
    let mut s = page();
    let to = s.place_of("To Z").unwrap();
    s.click_at(to.x + 10.0, to.y + 20.0);
    s.click("Oslo");
    let to = |s: &Screen<ui::UiState>, k: usize| s.ui().page.trips[k].to.clone();
    assert_eq!((to(&s, 1), to(&s, 2)), ("Rome".into(), "Oslo".into()));
    s.check();
}

#[test]
fn in_a_list_in_a_list() {
    let mut s = page();
    s.click("Y-b");
    assert!(s.shows("stop b of Y") && !s.shows("stop b of X"));
    s.check();
    s.press(NamedKey::Escape);
    assert!(!s.shows("stop b of Y"));
    // It follows its row, and goes with it.
    s.click("Z-a");
    s.ui_mut().page.trips.remove(0);
    s.update();
    assert!(s.shows("stop a of Z"));
    s.ui_mut().page.trips.pop();
    s.update();
    assert!(!s.shows("stop a of Z"));
}

#[test]
fn in_a_virtual_list_that_scrolled() {
    let mut s = page();
    let at = s.place_of("line 3").unwrap();
    s.point_at(at.x + 5.0, at.y + 5.0);
    s.wheel(3200.0);
    s.settle();
    let line = s
        .texts()
        .iter()
        .find(|t| t.starts_with("line "))
        .unwrap()
        .to_string();
    let n: usize = line[5..].parse().unwrap();
    assert!(n > 40, "{line}");
    let shown = format!("line {}", n + 40);
    s.click(&shown);
    assert!(s.ui().page.long[n + 40].open, "{shown}");
    let more = format!("more of {}", n + 40);
    let (host, pop) = (s.place_of(&shown).unwrap(), s.place_of(&more).unwrap());
    assert!((host.y - pop.y).abs() < 70.0, "{host:?} {pop:?}");
    s.check();
}

#[test]
fn it_holds_against_random_use() {
    page().monkey(11, 400);
}

#[test]
fn holds_up_under_stress() {
    crate::stress::stress(page, |ui, n| match n % 3 {
        0 => drop(ui.page.trips.pop()),
        1 => ui.page.trips = page().ui().page.trips.clone(),
        _ => crate::stress::shuffle(&mut ui.page.long, n / 3, |n| ui::Line {
            n: n as i32,
            open: n % 9 == 0,
        }),
    });
}
