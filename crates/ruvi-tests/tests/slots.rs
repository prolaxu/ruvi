//! Named slots, what a slot gives to the page, and props taken from the
//! component around.

use ruvi::testing::Screen;

mod ui {
    ruvi::include_ui!("slots");
}

fn fruit(name: &str, dense: bool) -> ui::Fruit {
    ui::Fruit {
        name: name.into(),
        count: 0,
        dense,
    }
}

fn page() -> Screen<ui::UiState> {
    let mut s = Screen::with_size(ui::UiState::new(), 600.0, 900.0);
    s.ui_mut().page.fruits = vec![fruit("fig", false), fruit("kiwi", true)];
    s.update();
    s
}

fn shows(s: &Screen<ui::UiState>, wanted: &[&str]) {
    for w in wanted {
        assert!(s.shows(w), "{w:?} is not in {:?}", s.texts());
    }
}

#[test]
fn what_is_given_and_what_is_not() {
    let mut s = page();
    shows(
        &s,
        &["plain bare", "my header", "my footer", "full has a footer"],
    );
    assert!(!s.shows("plain full") && !s.shows("bare has a footer"));
    s.click("open bare");
    s.click("open full");
    shows(&s, &["nothing in bare", "in full dense"]);
    s.check();
}

#[test]
fn in_rows_and_in_each_other() {
    let mut s = page();
    s.click("pick kiwi");
    shows(&s, &["picked kiwi"]);
    s.click("open kiwi");
    // The page's item in the slot, and `dense` from its own row's card.
    shows(&s, &["kiwi dense", "inner kiwi has a footer", "kiwi: 90"]);
    assert!(!s.shows("inner fig has a footer"), "fig's is closed");
    s.click("tune kiwi");
    s.click("open fig");
    shows(&s, &["fig roomy", "kiwi: 91", "fig: 90"]);
    s.ui_mut().page.fruits[0].dense = true;
    s.update();
    shows(&s, &["fig dense"]);
    s.check();
}

#[test]
fn what_a_slot_gives() {
    let mut s = page();
    shows(
        &s,
        &[
            "row fig",
            "row kiwi",
            "0 fig x0",
            "1 kiwi x0",
            "my fig roomy",
        ],
    );
    s.click("1 kiwi x0");
    s.click("1 kiwi x1");
    assert_eq!(s.ui().page.fruits[1].count, 2);
    s.ui_mut().page.dense = true;
    s.update();
    shows(&s, &["1 kiwi x2", "my kiwi dense", "my fig dense"]);
    s.check();
}

/// A reload saves the state and loads it into the new build.
#[test]
#[cfg(debug_assertions)]
fn state_in_slots_survives_a_reload() {
    use ruvi::View;
    let mut s = page();
    s.click("open kiwi");
    s.click("tune kiwi");
    let saved = s.ui().dev_save();
    let mut new = page();
    new.ui_mut().dev_load(&saved);
    new.update();
    shows(&new, &["kiwi: 91", "inner kiwi has a footer"]);
}

#[test]
fn a_monkey_finds_nothing() {
    page().monkey(7, 300);
}
