//! `v-model` in list rows, props a component changes, and `@update`.

use ruvi::testing::Screen;
use ruvi::{Key, ModifiersState, NamedKey};

mod ui {
    ruvi::include_ui!("models");
}

type S = Screen<ui::UiState>;

fn todo(name: &str) -> ui::Todo {
    ui::Todo {
        name: name.into(),
        ..Default::default()
    }
}

fn screen() -> S {
    let mut s = Screen::with_size(ui::UiState::new(), 900.0, 1400.0);
    let page = &mut s.ui_mut().page;
    page.todos = ["ann", "bob", "cy"].map(todo).into();
    page.cols = [("left", "k0"), ("right", "k1")]
        .map(|(title, k)| ui::Column {
            title: title.into(),
            cards: vec![todo(&format!("{k}a")), todo(&format!("{k}b"))],
        })
        .into();
    page.many = (0..200).map(|i| todo(&format!("many {i}"))).collect();
    s.update();
    s
}

/// Clicks the first `text` and puts the caret after it.
fn type_after(s: &mut S, text: &str, more: &str) {
    s.click(text);
    s.press(NamedKey::End);
    s.type_text(more);
}

fn names(s: &S) -> Vec<&str> {
    s.ui().page.todos.iter().map(|t| t.name.as_str()).collect()
}

#[test]
fn a_checkbox_changes_its_row() {
    let mut s = screen();
    s.click("tick bob");
    let done: Vec<bool> = s.ui().page.todos.iter().map(|t| t.done).collect();
    assert_eq!(done, [false, true, false]);
    assert!(s.shows("bob:true"), "the row is drawn again");
    s.check();
}

#[test]
fn assignments_in_a_row() {
    let mut s = screen();
    s.ui_mut().page.todos[1].n = 9_007_199_254_740_992;
    s.update();
    s.click("n2 is 0");
    assert_eq!(s.ui().page.todos[2].n, 2, "each step sees the one before");
    s.click("drop2");
    assert_eq!(names(&s), ["ann", "bob"], "its own row is gone");
    assert!(s.ui().page.todos.iter().all(|t| !t.done));
    s.click("drop0");
    assert!(s.ui().page.todos[0].done, "the row there now");
}

#[test]
fn typing_in_a_row() {
    let mut s = screen();
    type_after(&mut s, "bob", "by");
    assert_eq!(names(&s), ["ann", "bobby", "cy"]);
    assert_eq!(s.ui().page.edits, 2, "@change");
    assert!(s.shows("tick bobby"));
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.said, "sent bobby", "@submit has the row");
    assert_eq!(s.ui().focused_input(), Some("page.todos[].name"));

    // Each row has its own caret and its own steps to undo.
    type_after(&mut s, "cy", "d");
    let undo = |s: &mut S| s.press_with(ModifiersState::CONTROL, Key::Character("z".into()));
    undo(&mut s);
    undo(&mut s);
    assert_eq!(names(&s), ["ann", "bobby", "cy"]);
    s.check();
}

#[test]
fn tab_goes_from_row_to_row() {
    let mut s = screen();
    s.click("ann");
    s.press(NamedKey::End);
    // Past the row's n and drop buttons and the next one's checkbox.
    for _ in 0..4 {
        s.press(NamedKey::Tab);
    }
    s.type_text("!");
    assert_eq!(names(&s), ["ann", "bob!", "cy"]);
    for _ in 0..4 {
        s.press_with(ModifiersState::SHIFT, Key::Named(NamedKey::Tab));
    }
    s.type_text("?");
    assert_eq!(names(&s), ["ann?", "bob!", "cy"]);
}

#[test]
fn focus_by_path() {
    let mut s = screen();
    s.ui_mut().focus(Some("page.todos[2].name"));
    s.type_text("!");
    s.ui_mut().focus(Some("page.cols[1].cards[1].name"));
    s.type_text("!");
    s.ui_mut().focus(Some("page.cols[1].title"));
    s.type_text("!");
    let page = &s.ui().page;
    assert_eq!(names(&s), ["ann", "bob", "cy!"]);
    assert_eq!(page.cols[1].cards[1].name, "k1b!");
    assert_eq!(page.cols[1].title, "right!");
}

#[test]
fn a_row_that_goes_takes_the_keyboard_with_it() {
    let mut s = screen();
    s.ui_mut().focus(Some("page.todos[2].name"));
    s.type_text("!");
    s.ui_mut().page.todos.pop();
    s.update();
    s.type_text("lost");
    s.ui_mut().page.todos.push(todo("new"));
    s.update();
    s.type_text("lost");
    assert_eq!(names(&s), ["ann", "bob", "new"]);
    assert_eq!(s.ui().focused_input(), None);
}

#[test]
fn a_list_in_a_list() {
    let mut s = screen();
    type_after(&mut s, "k1a", "X");
    type_after(&mut s, "left", "Y");
    let cols = &s.ui().page.cols;
    assert_eq!(cols[1].cards[0].name, "k1aX");
    assert_eq!(cols[0].title, "leftY");
    s.click("k0b");
    let black = [0.0, 0.0, 0.0, 1.0];
    let dark = s.drawn().iter().filter(|b| b.bg_color_start == black);
    assert_eq!(dark.count(), 1, "only this one is `focused`");
}

#[test]
fn in_a_virtual_list() {
    let mut s = screen();
    let at = s.place_of("many 0").expect("shown");
    s.point_at(at.x + 5.0, at.y + 5.0);
    s.wheel(1200.0);
    s.settle();
    let first: usize = (0..200)
        .find(|i| s.place_of(&format!("many {i}")).is_some_and(|r| r.y > at.y))
        .expect("rows");
    assert!(first > 10, "scrolled to {first}");
    type_after(&mut s, &format!("many {first}"), "!");
    assert_eq!(s.ui().page.many[first].name, format!("many {first}!"));
    // Scrolled away, it still has the keyboard.
    s.wheel(-1200.0);
    s.settle();
    s.type_text("!");
    assert_eq!(s.ui().page.many[first].name, format!("many {first}!!"));
}

#[test]
fn trim_leaves_no_spaces_around() {
    let mut s = screen();
    s.ui_mut().focus(Some("page.trimmed"));
    s.type_text(" a b ");
    assert_eq!(s.ui().page.trimmed, " a b ", "not while typing");
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.said, "[a b]", "before @submit");
    s.type_text("  ");
    s.click("save");
    assert_eq!(s.ui().page.said, "[a b]", "before the click's action");
    s.ui_mut().focus(Some("page.trimmed"));
    s.type_text(" ");
    s.press(NamedKey::Escape);
    assert_eq!(s.ui().page.trimmed, "a b");
}

#[test]
fn update_without_v_model() {
    let mut s = screen();
    s.click("upper");
    s.type_text("abc");
    assert_eq!(s.ui().page.upper, "ABC", "each letter went to the handler");
    s.press(NamedKey::Backspace);
    assert_eq!(s.ui().page.upper, "AB");
    s.click("fold told");
    assert!(s.ui().page.was && !s.ui().page.open, "told, not changed");
    assert_eq!(s.ui().page.folds, 3, "its own size, and told of it");
}

#[test]
fn a_prop_that_is_not_given_is_its_own_state() {
    let mut s = screen();
    s.click("fold own");
    assert!(s.shows("own is 3 new"));
    s.click("name own");
    assert!(s.shows("own is 3 set own"));
    s.click("fold right");
    assert!(s.shows("right is 3 new"), "one per row");
    assert!(!s.shows("left is 3 new"));
    s.click("fold bound");
    s.click("name bound");
    let page = &s.ui().page;
    assert_eq!((page.open, page.folds), (true, 1));
    assert_eq!(page.said, "set bound");
    s.check();
}

#[test]
fn events_with_items_and_several_values() {
    let mut s = screen();
    s.click("open bob");
    assert_eq!(s.ui().page.said, "open bob");
    s.click("move bob");
    assert_eq!(s.ui().page.said, "1 to 2");
    assert!(s.shows("no note bob"), "an Option that isn't given");
    s.ui_mut().page.many[3].done = true;
    s.update();
    assert!(s.shows("note last"));
    s.click("open many 3");
    assert_eq!(s.ui().page.said, "many 3:true");
    s.click("move many 3");
    assert_eq!(s.ui().page.said, "0-1");
}

#[test]
fn holds_up_under_stress() {
    let new = |n: usize| todo(&format!("new {n}"));
    crate::stress::stress(screen, |ui, n| match n % 4 {
        0 => crate::stress::shuffle(&mut ui.page.todos, n / 4, new),
        1 => crate::stress::shuffle(&mut ui.page.many, n / 4, new),
        2 => ui.focus(Some(&format!("page.todos[{}].name", n / 4 % 6))),
        _ => match ui.page.cols.first_mut() {
            Some(c) if n % 5 > 0 => crate::stress::shuffle(&mut c.cards, n / 4, new),
            _ => drop(ui.page.cols.pop()),
        },
    });
}
