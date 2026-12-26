//! `v-by`: rows in the order of another list. `v-watch`: work that follows
//! what it reads. `cell()`: a field by a name that the state has.

use ruvi::testing::Screen;
use ruvi::View;

mod ui {
    ruvi::include_ui!("ordered");
}

fn page() -> Screen<ui::UiState> {
    Screen::with_size(ui::UiState::new(), 400.0, 600.0)
}

/// In the middle of the `n`th box with this id; a row at its text.
fn click(s: &mut Screen<ui::UiState>, id: &str, n: usize) {
    let [x, y, w, h] = super::places(s, id)[n];
    s.click_at(x + if id == "row" { 5.0 } else { w / 2.0 }, y + h / 2.0);
}

fn rows(s: &Screen<ui::UiState>) -> Vec<String> {
    let all = s.texts().into_iter().filter(|t| t.ends_with('|'));
    all.map(|t| t.to_string()).collect()
}

#[test]
fn rows_are_in_the_order_of_the_other_list() {
    let mut s = page();
    assert_eq!(
        rows(&s),
        [
            "1 fig 16777216 16777217 1 €|",
            "2 lime 0 0 2 €|",
            "0 pear 7 7 3 €|"
        ],
        "i is the place in the Vec; cell() has all digits"
    );
    click(&mut s, "turn", 0);
    assert!(rows(&s)[0].starts_with("0 pear"), "{:?}", rows(&s));
    click(&mut s, "cheap", 0);
    assert_eq!(rows(&s).len(), 2);
    assert!(rows(&s)[0].starts_with("2 lime"), "{:?}", rows(&s));
    // The app's own list is as it was.
    let names: Vec<&str> = s.ui().shop.fruits.iter().map(|f| &*f.name).collect();
    assert_eq!(names, ["pear", "fig", "lime"]);
    click(&mut s, "other", 0);
    assert_eq!(rows(&s)[0], "2 lime 0 0 |", "no such field");
    click(&mut s, "none", 0);
    assert_eq!(rows(&s), [""; 0]);
    s.check();
}

#[test]
fn clicks_reach_the_item_that_is_shown() {
    let mut s = page();
    click(&mut s, "row", 0);
    assert_eq!(s.ui().shop.said, "1 fig");
    click(&mut s, "row", 2);
    assert_eq!(s.ui().shop.said, "0 pear");
    click(&mut s, "dear", 0);
    assert_eq!(s.ui().shop.fruits[1].price, 11.0);
    assert!(rows(&s)[2].starts_with("1 fig"), "{:?}", rows(&s));
    // What the entry has.
    click(&mut s, "mark", 1);
    let marked: Vec<bool> = s.ui().order.shown.iter().map(|p| p.marked).collect();
    assert_eq!(marked, [false, true, false]);
    let red: Vec<bool> = s
        .ui()
        .meta()
        .box_ids
        .iter()
        .zip(s.ui().boxes())
        .filter(|(id, _)| **id == Some("row"))
        .map(|(_, b)| b.bg_color_start[3] > 0.0)
        .collect();
    assert_eq!(red[..3], [false, true, false]);
}

#[test]
fn it_runs_when_what_it_reads_changed() {
    let mut s = page();
    let ran = |s: &Screen<ui::UiState>| s.ui().order.ran;
    assert_eq!(ran(&s), 1, "at the start");
    assert!(s.shows("1 times, 3 rows, 6"), "{:?}", s.texts());
    click(&mut s, "other", 0);
    click(&mut s, "mark", 0);
    s.update();
    assert_eq!(ran(&s), 1, "it doesn't read those");
    click(&mut s, "turn", 0);
    assert_eq!(ran(&s), 2);
    // What it changes is what the stores work something out from, and that is
    // what the other one reads: all in one go.
    let counts = |s: &Screen<ui::UiState>| {
        let o = &s.ui().order;
        (o.ran, o.total, o.copied, o.double)
    };
    click(&mut s, "cheap", 0);
    assert_eq!(counts(&s), (3, 2, 2, 4));
    assert!(s.shows("3 times, 2 rows, 4"), "{:?}", s.texts());
    click(&mut s, "first", 0);
    assert_eq!(counts(&s), (4, 3, 3, 6), "a field of an item");
}
