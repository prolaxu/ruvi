use super::*;

page!(th, "th");
page!(markup_table, "markup-table");
page!(tr, "tr");
page!(td, "td");
page!(timeline, "timeline");
page!(timeline_entry, "timeline-entry");

#[test]
fn markup_table() {
    let s = markup_table::screen();
    assert_eq!(s.texts(), ["Cell", "Other"]);
    assert_eq!(by_id(&s, "table")[0].extra[0], 1.0);
    assert_eq!(by_id(&s, "bare")[0].extra[0], 0.0, "bordered=false");
}

#[test]
fn tr() {
    let mut s = tr::screen();
    let (name, size) = (label(&s, "Name").x, label(&s, "Size").x);
    assert_eq!(
        (name, size),
        (label(&s, "a.txt").x, label(&s, "12").x),
        "columns line up"
    );
    s.click("a.txt");
    assert_eq!(s.ui().page.opened, 1);
    assert!(by_id(&s, "row")[0].bg_color_start[3] > 0.0, "active");
}

#[test]
fn td() {
    let s = td::screen();
    assert!(s.shows("Inside"));
    assert!(s.shows("42"), "a number");
    assert!(label(&s, "Head").weight > label(&s, "Cell").weight);
    let cell = label(&s, "Cell");
    // "Cell" is four half-size characters wide in tests.
    assert!(
        near(cell.x + cell.size * 2.0, 320.0),
        "align=right: {}",
        cell.x
    );
}

#[test]
fn timeline() {
    let s = timeline::screen();
    assert_eq!(s.texts(), ["Ordered", "Shipped"]);
}

#[test]
fn timeline_entry() {
    let s = timeline_entry::screen();
    assert_eq!(s.texts(), ["Shipped", "Today", "By train", "Ordered"]);
    let dots = s.ui().boxes().iter();
    let dots = dots.filter(|b| b.bg_color_start == timeline_entry::colors::PRIMARY);
    assert_eq!(dots.count(), 1);
    let red = s.ui().boxes().iter();
    let red = red.filter(|b| b.bg_color_start == timeline_entry::colors::NEGATIVE);
    assert_eq!(red.count(), 1, "color");
    let lines = s.ui().boxes().iter();
    let lines = lines.filter(|b| b.bg_color_start == timeline_entry::colors::LINE);
    let lines: Vec<_> = lines.map(|b| b.rect[1] + b.rect[3]).collect();
    // The page has 16 between its entries.
    let next = label(&s, "Ordered").y - 16.0;
    assert!(lines.len() == 1 && near(lines[0], next), "{lines:?} {next}");
}

#[test]
fn th() {
    let mut s = th::screen();
    let color = |s: &Screen<th::UiState>, t: &str| label(s, t).color;
    assert_eq!(color(&s, "Name"), th::colors::TEXT);
    assert_eq!(color(&s, "Size"), th::colors::MUTED);
    s.click("Name");
    assert!(s.ui().page.down);
    s.click("Size");
    assert_eq!(color(&s, "Size"), th::colors::TEXT);
    assert!(label(&s, "Size").x > 250.0, "align=right");
}
