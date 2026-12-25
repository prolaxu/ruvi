//! Lists in lists in lists, and components that have lists of their own in
//! the rows of others.

use ruvi::testing::Screen;

mod ui {
    ruvi::include_ui!("deep");
}

fn page() -> Screen<ui::UiState> {
    let mut s = Screen::with_size(ui::UiState::new(), 900.0, 1400.0);
    let task = |name: &str| ui::Task {
        name: name.into(),
        done: false,
    };
    let group = |name: &str| ui::Group {
        name: name.into(),
        tasks: vec![task("a"), task("b")],
    };
    let area = |name: &str| ui::Area {
        name: name.into(),
        groups: vec![group("p"), group("q")],
    };
    let mark = |sign: &str| ui::Mark { sign: sign.into() };
    let page = &mut s.ui_mut().page;
    page.areas = vec![area("X"), area("Y")];
    page.marks = vec![mark("+"), mark("-")];
    s.update();
    s
}

fn shows(s: &Screen<ui::UiState>, wanted: &[&str]) {
    for w in wanted {
        assert!(s.shows(w), "{w:?} is not in {:?}", s.texts());
    }
}

#[test]
fn three_deep_each_row_shows_and_does_its_own() {
    let mut s = page();
    shows(&s, &["X/p/a 000", "X/q/b 011", "Y/p/a 100", "Y/q/b 111"]);
    s.click("Y/q/a 110");
    shows(&s, &["said 1.1.0"]);
    s.click("area Y");
    shows(&s, &["said area 1"]);
    s.click_nth("open b", 2);
    assert!(s.ui().page.areas[1].groups[0].tasks[1].done);
    assert_eq!(s.count("done b"), 1);
    s.check();
}

#[test]
fn a_change_of_what_is_around_shows() {
    let mut s = page();
    // Only the outermost item changes, not the rows that show it.
    s.ui_mut().page.areas[1].name = "Z".into();
    s.update();
    shows(&s, &["Z/q/b 111", "+Z", "more Zp 0 last 0"]);
    assert!(!s.texts().iter().any(|t| t.contains('Y')));
    s.ui_mut().page.areas[0].groups[1].name = "r".into();
    s.update();
    shows(&s, &["X/r/a 010"]);
    s.ui_mut().page.areas.remove(0);
    s.update();
    shows(&s, &["Z/p/a 000", "Z/q/b 011"]);
    assert!(!s.texts().iter().any(|t| t.starts_with("X/")));
    s.check();
}

#[test]
fn a_field_three_deep_is_edited() {
    let mut s = page();
    s.ui_mut()
        .focus(Some("page.areas[1].groups[0].tasks[1].name"));
    s.update();
    s.type_text("!");
    assert_eq!(s.ui().page.areas[1].groups[0].tasks[1].name, "b!");
    shows(&s, &["Y/p/b! 101"]);
    s.check();
}

#[test]
fn a_shared_list_in_every_row() {
    let mut s = page();
    shows(&s, &["+X", "-X", "+Y", "-Y"]);
    s.click("-Y");
    shows(&s, &["said Y-"]);
    s.ui_mut().page.marks[1].sign = "*".into();
    s.update();
    shows(&s, &["*X", "*Y"]);
    s.check();
}

#[test]
fn components_with_lists_of_their_own() {
    let mut s = page();
    s.click("more Yp 0 last 0");
    s.click("more Yp 1 last 0");
    s.click("more Xq 0 last 0");
    shows(&s, &["Yp:1", "Yp:4", "Xq:2", "more Yq 0 last 0"]);
    assert!(!s.shows("Xq:3"));
    s.click("Yp:4");
    shows(&s, &["more Yp 2 last 4", "said Yp day 4"]);
    s.click("Xq:1");
    shows(&s, &["more Xq 1 last 1", "said Xq day 1"]);
    s.check();
}

#[test]
fn it_holds_against_random_use() {
    page().monkey(7, 400);
}

#[test]
fn holds_up_under_stress() {
    crate::stress::stress(page, |ui, n| match ui.page.areas.last_mut() {
        Some(a) if n % 3 > 0 => match a.groups.first_mut() {
            Some(g) if n % 5 > 0 => drop(g.tasks.pop()),
            _ => a.groups.reverse(),
        },
        _ => ui.page.areas = page().ui().page.areas.clone(),
    });
}
