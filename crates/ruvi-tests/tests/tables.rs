//! More than one `<data-table>` on a page, and one in a `<dialog>`.
use ruvi::testing::Screen;
use ruvi::{NamedKey, View};

mod ui {
    ruvi::include_ui!("tables");
}

type Page = Screen<ui::UiState>;

fn screen() -> Page {
    let mut s = Screen::with_size(ui::UiState::new(), 1000.0, 700.0);
    s.check();
    s
}

/// The labels in the box with this `id`, not those under the dialog it is in.
fn labels<'a>(s: &'a Page, id: &str) -> Vec<&'a ruvi::TextLabel> {
    let meta = s.ui().meta();
    let k = meta.box_ids.iter().position(|b| *b == Some(id));
    let k = k.expect("a box");
    let r = s.drawn()[k].bounds();
    let mut layers = meta.layers.iter();
    let own = layers.rfind(|l| l.boxes.0 <= k && k < l.boxes.1);
    let (from, to) = own.map_or((0, usize::MAX), |l| l.texts);
    let all = s.labels().iter().enumerate();
    let all = all.filter(|(i, t)| (from..to).contains(i) && !t.text.is_empty());
    let all = all.filter(|(_, t)| r.contains(t.x + 1.0, t.y + 1.0));
    all.map(|(_, t)| t).collect()
}

/// Their texts, from the top and from the left, without icons.
fn texts(s: &Page, id: &str) -> Vec<String> {
    let mut all = labels(s, id);
    all.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
    let icon = |t: &str| t.starts_with(|c: char| ('\u{e000}'..'\u{f8ff}').contains(&c));
    all.retain(|t| !icon(&t.text));
    all.into_iter().map(|t| t.text.to_string()).collect()
}

/// Clicks `text` in the box with this `id`.
fn click(s: &mut Page, id: &str, text: &str) {
    let t = labels(s, id).into_iter().find(|t| t.text == text);
    let (x, y) = t.map(|t| (t.x + 3.0, t.y + 6.0)).expect("a text");
    s.click_at(x, y);
    s.wait(0.5);
}

/// The numbers in the first column.
fn numbers(s: &Page, id: &str) -> Vec<u32> {
    let all = texts(s, id).into_iter().skip_while(|t| t != "Name").skip(1);
    let all = all.take_while(|t| t != "Rows per page");
    all.filter_map(|t| t.parse().ok()).collect()
}

#[test]
fn two_tables_over_one_list_are_two() {
    let mut s = screen();
    assert_eq!(numbers(&s, "left"), [1, 2, 3, 4]);
    assert_eq!(numbers(&s, "right"), [1, 2, 3, 4]);
    // Each has its own order, page and choice.
    click(&mut s, "left", "No.");
    click(&mut s, "left", "No.");
    assert_eq!(numbers(&s, "left"), [12, 11, 10, 9]);
    assert_eq!(numbers(&s, "right"), [1, 2, 3, 4]);
    click(&mut s, "right", "4");
    assert_eq!(
        numbers(&s, "right"),
        [1, 2, 3, 4],
        "that is a row, not a page"
    );
    s.reader_press("Next page");
    assert_eq!(numbers(&s, "left"), [8, 7, 6, 5]);
    assert_eq!(numbers(&s, "right"), [1, 2, 3, 4]);
    // The checkbox of the first row.
    let one = labels(&s, "right").into_iter().find(|t| t.text == "1");
    let (x, y) = one.map(|t| (t.x - 36.0, t.y + 8.0)).expect("row 1");
    s.click_at(x, y);
    assert_eq!((&*s.ui().page.left, &*s.ui().page.right), ("", "1"));
    // A change of the list shows in both.
    s.ui_mut().page.parts.retain(|p| p.id != 3 && p.id != 7);
    s.update();
    assert_eq!(numbers(&s, "right"), [1, 2, 4, 5]);
    assert!(!numbers(&s, "left").contains(&7));
}

#[test]
fn a_table_in_a_dialog() {
    let mut s = screen();
    s.click("Choose a part");
    s.wait(1.0);
    s.check();
    assert_eq!(numbers(&s, "inside"), [1, 2, 3, 4, 5]);
    // Sorted, filtered, in pages.
    click(&mut s, "inside", "No.");
    click(&mut s, "inside", "No.");
    assert_eq!(numbers(&s, "inside"), [12, 11, 10, 9, 8]);
    assert_eq!(numbers(&s, "left"), [1, 2, 3, 4], "not those under it");
    s.ui_mut().page.word = "part b".into();
    s.update();
    assert_eq!(numbers(&s, "inside").len(), 1);
    s.ui_mut().page.word = String::new();
    s.update();
    // A menu over the dialog: the click picks, and only the menu closes.
    s.reader_press("Columns");
    s.wait(0.5);
    s.press(NamedKey::Escape);
    s.wait(0.5);
    assert!(s.ui().page.open, "Esc closes the menu, not the dialog");
    // A cell's form too.
    let name = s.ui().page.parts[11].name.clone();
    click(&mut s, "inside", &name);
    assert!(s.shows("New name"));
    s.type_text("x");
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.parts[11].name, format!("{name}x"));
    assert!(s.ui().page.open);
    s.check();
    s.press(NamedKey::Escape);
    s.wait(0.5);
    assert!(!s.ui().page.open);
}

#[test]
fn a_table_of_cards_in_a_dialog() {
    let mut s = screen();
    s.click("Choose a part");
    s.resize(360.0, 640.0);
    s.wait(1.0);
    s.check();
    assert!(s.shows("Sort by"));
    // The same cell, now in a card, with its form. It is at the right, as
    // all values there.
    let name = s.ui().page.parts[0].name.clone();
    let own = labels(&s, "inside").into_iter().find(|t| t.text == name);
    assert!(own.expect("its name").x > 240.0);
    click(&mut s, "inside", &name);
    assert!(s.shows("New name"));
    s.type_text("y");
    assert!(s.ui().focused_input().is_some());
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.parts[0].name, format!("{name}y"));
    assert!(!s.shows("New name"));
}
