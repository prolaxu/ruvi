//! `:key`: the state of a component in a row goes where its item goes.

use ruvi::testing::Screen;

mod ui {
    ruvi::include_ui!("keyed");
}

fn note(id: u64, name: &str) -> ui::Note {
    ui::Note {
        // Too big for an `f32` to tell apart.
        id: 9_007_199_254_740_000 + id,
        name: name.into(),
    }
}

fn page() -> Screen<ui::UiState> {
    let mut s = Screen::with_size(ui::UiState::new(), 600.0, 800.0);
    let group = |name: &str| ui::Group {
        name: name.into(),
        notes: vec![note(1, "A"), note(2, "B")],
    };
    s.ui_mut().page.notes = vec![note(1, "A"), note(2, "B"), note(3, "C")];
    s.ui_mut().page.groups = vec![group("x"), group("y")];
    s.update();
    s
}

fn shows(s: &Screen<ui::UiState>, wanted: &[&str]) {
    for w in wanted {
        assert!(s.shows(w), "{w:?} is not in {:?}", s.texts());
    }
}

#[test]
fn it_follows_an_item_that_moves() {
    let mut s = page();
    s.click("B opened 0 of 1");
    s.click("at B opened 0 of 1");
    s.ui_mut().page.notes.swap(0, 1);
    s.update();
    shows(&s, &["B opened 1 of 1", "A opened 0 of 1"]);
    // Without a key it stays where it was.
    shows(&s, &["at B opened 0 of 1", "at A opened 1 of 1"]);
    s.check();
}

#[test]
fn it_goes_with_its_item_and_starts_anew() {
    let mut s = page();
    s.click("A opened 0 of 1");
    s.click("C opened 0 of 1");
    s.ui_mut().page.notes.remove(0);
    s.update();
    shows(&s, &["B opened 0 of 1", "C opened 1 of 1"]);
    s.ui_mut().page.notes.insert(0, note(1, "A"));
    s.ui_mut().page.notes.push(note(4, "D"));
    s.update();
    shows(
        &s,
        &["A opened 0 of 1", "C opened 1 of 1", "D opened 0 of 1"],
    );
    // Every one started, those for spare rows too.
    assert!(s.ui().keyed.iter().all(|n| n.started == 1));
    assert_eq!(s.ui().keyed.len(), 6);
    s.check();
}

#[test]
fn in_a_list_in_a_list_by_both_keys() {
    let mut s = page();
    s.click("yA opened 0 of 1");
    s.ui_mut().page.groups.swap(0, 1);
    s.ui_mut().page.groups[0].notes.swap(0, 1);
    s.update();
    shows(
        &s,
        &["yA opened 1 of 1", "xA opened 0 of 1", "yB opened 0 of 1"],
    );
    s.ui_mut().page.groups.remove(0);
    s.update();
    assert!(!s
        .texts()
        .iter()
        .any(|t| t.starts_with('x') && t.contains("opened 1")));
    s.check();
}

#[test]
fn holds_up_under_stress() {
    let new = |n: usize| note(n as u64, "New");
    crate::stress::stress(page, |ui, n| match ui.page.groups.last_mut() {
        Some(g) if n % 3 == 0 => crate::stress::shuffle(&mut g.notes, n / 3, new),
        Some(_) if n % 31 == 1 => drop(ui.page.groups.pop()),
        _ => crate::stress::shuffle(&mut ui.page.notes, n / 3, new),
    });
}
