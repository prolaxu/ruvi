use super::*;
use ruvi::{Key, ModifiersState, NamedKey};

page!(data_table, "data-table");
page!(th, "th");
page!(markup_table, "markup-table");
page!(tr, "tr");
page!(td, "td");
page!(popup_edit, "popup-edit");
page!(timeline, "timeline");
page!(timeline_entry, "timeline-entry");

#[test]
fn markup_table() {
    let s = markup_table::screen();
    assert_eq!(s.texts()[..2], ["Cell", "Other"]);
    assert_eq!(by_id(&s, "table")[0].extra[0], 1.0);
    let bare = by_id(&s, "bare")[0];
    assert_eq!(bare.extra[0], 0.0, "bordered=false");
    assert_eq!(bare.bg_color_start, CLEAR, "flat");
    assert!(
        by_id(&s, "table")[0].style[0] > 0.0 && bare.style[0] == 0.0,
        "square"
    );
}

#[test]
fn table_lines() {
    let s = markup_table::screen();
    let rect = |id: &str| by_id(&s, id)[0].rect;
    let lines = s.ui().boxes().iter();
    let lines = lines.filter(|b| b.bg_color_start == markup_table::colors::LINE);
    let lines: Vec<[f32; 4]> = lines.map(|b| b.rect).collect();
    let (all, first, second) = (rect("lined"), rect("first"), rect("second"));
    assert_eq!(first[0], all[0] + 1.0, "from edge to edge");
    assert!(second[3] < rect("usual")[3], "dense, from the table");
    let across = |y: f32| {
        lines
            .iter()
            .any(|l| l[1] == y && l[3] == 1.0 && l[2] == first[2])
    };
    assert_eq!(second[1], first[1] + first[3] + 1.0);
    assert!(across(second[1] - 1.0), "{lines:?}");
    assert!(across(all[1]), "the first one's is on the border");
    // With cells, also between the columns, as high as the row.
    let (row, aa, ab, bb) = (rect("low"), rect("ba"), rect("ab"), rect("bb"));
    assert_eq!(aa[3], row[3], "a short cell is as high as the row");
    assert_eq!(ab[0], bb[0], "columns line up");
    assert_eq!(bb[0], aa[0] + aa[2] + 1.0);
    let down = [bb[0] - 1.0, row[1], 1.0, row[3]];
    assert!(lines.contains(&down), "{down:?} in {lines:?}");
}

#[test]
fn table_on_a_phone() {
    let mut s = markup_table::screen();
    let (one, three) = (label(&s, "One").x, label(&s, "Three").x);
    assert!(three - one > 600.0, "all of a wide window");
    s.resize(320.0, 2000.0);
    s.check();
    let (uno, due) = (label(&s, "uno").x, label(&s, "due").x);
    assert_eq!(due, label(&s, "Two").x, "columns line up");
    assert!(due - uno > 190.0, "a third of 600: {}", due - uno);
    let place = |s: &Screen<markup_table::UiState>, t: &str| s.place_of(t).expect("shown").x;
    let y = label(&s, "uno").y;
    s.point_at(100.0, y);
    s.wheel_sideways(9999.0);
    assert!(
        place(&s, "tre") < 200.0,
        "scrolled to: {}",
        place(&s, "tre")
    );
    s.click("due");
    assert_eq!(s.ui().page.picked, "wide");
    let long = |s: &Screen<markup_table::UiState>, start: &str| {
        let mut all = s.ui().texts().iter();
        let t = all.find(|t| t.text.starts_with(start)).expect("shown");
        t.wrap
    };
    assert!(long(&s, "B2") > 0.0, "goes on in the next line");
    assert!(long(&s, "B3") < 0.0, "cut short");
    assert!(by_id(&s, "low")[0].rect[3] > 60.0);
    assert!(by_id(&s, "cut")[0].rect[3] < 45.0);
}

#[test]
fn table_that_loads() {
    let mut s = markup_table::screen();
    s.click("Reload");
    assert_eq!(s.ui().page.picked, "busy");
    s.ui_mut().page.picked.clear();
    s.ui_mut().page.loading = true;
    s.update();
    let out = s.read_out();
    assert!(out.contains("status \"Loading\""), "{out}");
    s.click("Reload");
    assert_eq!(s.ui().page.picked, "", "covered");
    s.ui_mut().page.loading = false;
    s.update();
    s.click("Reload");
    assert_eq!(s.ui().page.picked, "busy");
}

#[test]
fn table_of_thousands() {
    let mut s = markup_table::screen();
    s.resize(1000.0, 2000.0);
    let first = label(&s, "Line 0");
    let (x, y) = (first.x + 5.0, first.y + 5.0);
    let head = s.place_of("Thousands").map(|r| (r.x, r.y));
    s.point_at(x, y);
    s.wheel(40.0 * 3000.0);
    assert!(s.shows("Line 3001") && !s.shows("Line 1"));
    assert_eq!(s.place_of("Thousands").map(|r| (r.x, r.y)), head, "stays");
    assert_eq!(head.map(|h| h.0), Some(label(&s, "Line 3001").x));
    s.click("Line 3002");
    assert_eq!(s.ui().page.picked, "Line 3002");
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
    let high = |id: &str| by_id(&s, id)[0].rect[3];
    assert!(by_id(&s, "row")[0].bg_color_start[3] > 0.0, "active");
    assert!(high("small") < high("row"), "dense");
    let line = by_id(&s, "lined")[1];
    assert_eq!(line.bg_color_start, tr::colors::LINE);
    assert_eq!(line.rect[1], by_id(&s, "lined")[0].rect[1] - 1.0);
    let out = s.read_out();
    assert_eq!(out.matches(", selected").count(), 1, "{out}");
    assert!(out.contains("columnheader \"Name\""), "{out}");
    s.press(ruvi::NamedKey::Tab);
    s.press(ruvi::NamedKey::Enter);
    assert_eq!(s.ui().page.opened, 2, "with the keyboard");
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
    let rect = |id: &str| by_id(&s, id)[0].rect;
    assert!(rect("wraps")[3] > 30.0, "two lines");
    assert!(rect("cuts")[3] < 20.0, "one");
    let (roomy, tight) = (rect("roomy"), rect("tight"));
    assert!(roomy[3] > tight[3] && tight[3] > rect("cuts")[3]);
    assert_eq!(label(&s, "Lined").x, 12.0);
    let too = label(&s, "Lined too");
    assert!(near(too.x + too.size * 9.0 / 4.0, 160.0), "align=center");
}

#[test]
fn timeline() {
    let s = timeline::screen();
    assert_eq!(s.texts()[..2], ["Ordered", "Shipped"]);
    let dots = |c: [f32; 4]| {
        s.ui()
            .boxes()
            .iter()
            .filter(|b| b.bg_color_start == c)
            .count()
    };
    assert_eq!(dots(timeline::colors::PRIMARY), 2);
    assert_eq!(dots(timeline::colors::INFO), 1, "the timeline's color");
    assert_eq!(dots(timeline::colors::NEGATIVE), 1, "or its own");
}

#[test]
fn comfortable_timeline() {
    let mut s = timeline::screen();
    let (day, paid) = (label(&s, "Monday"), label(&s, "Paid"));
    assert!(day.x < paid.x && near(day.y, paid.y), "beside the title");
    assert_eq!(paid.x, label(&s, "Packed").x, "without a subtitle too");
    s.resize(320.0, 800.0);
    let (day, paid) = (label(&s, "Monday"), label(&s, "Paid"));
    assert!(day.x == paid.x && day.y > paid.y, "under it on a phone");
    assert_eq!(s.count("Monday"), 1);
}

#[test]
fn timeline_entry() {
    let s = timeline_entry::screen();
    assert_eq!(s.texts()[..4], ["Shipped", "Today", "By train", "Ordered"]);
    assert!(s.shows("By card") && s.shows("Own title") && s.shows("Own subtitle"));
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
    let info = s.ui().boxes().iter();
    let mut info = info.filter(|b| b.bg_color_start == timeline_entry::colors::INFO);
    assert_eq!(
        info.next().map(|b| b.rect[2]),
        Some(24.0),
        "room for its icon"
    );
    assert_eq!(label(&s, "Paid").x, label(&s, "Shipped").x);
    assert!(label(&s, "January").size > label(&s, "Shipped").size);
    assert!(label(&s, "Aside").x < label(&s, "Beside").x);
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
    assert!(
        label(&s, "A name that is much too long").wrap < 0.0,
        "cut short"
    );
    let high = |id: &str| by_id(&s, id)[0].rect[3];
    assert!(high("roomy") > high("tight"), "dense");
    let out = s.read_out();
    assert!(out.contains("columnheader \"Size, sorted up\""), "{out}");
    assert!(out.contains("columnheader \"Name\"") && !out.contains("Name, sorted"));
    s.press(ruvi::NamedKey::Tab);
    s.press(ruvi::NamedKey::Enter);
    assert_eq!(color(&s, "Name"), th::colors::TEXT, "with the keyboard");
}

/// The texts in the table with this `id`, line after line, without icons.
fn lines(s: &Screen<data_table::UiState>, id: &str) -> Vec<Vec<String>> {
    let r = by_id(s, id)[0].bounds();
    let all = s.ui().texts().iter();
    let mut all: Vec<_> = all
        .filter(|t| r.contains(t.x + 1.0, t.y + 1.0) && !t.text.is_empty())
        .filter(|t| {
            !t.text
                .starts_with(|c: char| ('\u{e000}'..'\u{f8ff}').contains(&c))
        })
        .collect();
    all.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
    let mut out: Vec<(f32, Vec<(f32, String)>)> = Vec::new();
    for t in all {
        match out.last_mut().filter(|l| (l.0 - t.y).abs() < 6.0) {
            Some(l) => l.1.push((t.x, t.text.to_string())),
            None => out.push((t.y, vec![(t.x, t.text.to_string())])),
        }
    }
    let across = |(_, mut l): (f32, Vec<(f32, String)>)| {
        l.sort_by(|a, b| a.0.total_cmp(&b.0));
        l.into_iter().map(|t| t.1).collect()
    };
    out.into_iter().map(across).collect()
}

/// The first texts of the rows of a table, after `skip` lines.
fn first(s: &Screen<data_table::UiState>, id: &str, skip: usize, n: usize) -> Vec<String> {
    let lines = lines(s, id).into_iter().skip(skip).take(n);
    lines.map(|l| l[0].clone()).collect()
}

/// Clicks the `n`th place that shows `text` in the table with this `id`.
fn click_in(s: &mut Screen<data_table::UiState>, id: &str, text: &str) {
    let r = by_id(s, id)[0].bounds();
    let mut all = s.ui().texts().iter();
    let t = all.find(|t| t.text == text && r.contains(t.x + 1.0, t.y + 1.0));
    let t = t.unwrap_or_else(|| panic!("{id} has no {text:?}: {:?}", lines(s, id)));
    let (x, y) = (t.x + 3.0, t.y + 5.0);
    s.click_at(x, y);
}

#[test]
fn data_table_of_the_store() {
    let mut s = data_table::screen();
    let shown = lines(&s, "usual");
    assert_eq!(shown[0], ["Parts"]);
    assert_eq!(shown[1], ["No.", "Name", "Price", "Made"], "not New");
    assert_eq!(shown[2], ["1", "nut 1", "9.25 €", "2026-02-02"]);
    assert_eq!(shown.len(), 2 + 10 + 1);
    assert_eq!(shown[12], ["Rows per page", "10", "1-10 of 43"]);
    // Heads and cells of a column are in line, numbers on their right side.
    let cell = |text: &str| around(&s, text).rect;
    for (head, text) in [
        ("Name", "nut 1"),
        ("Price", "9.25 €"),
        ("Made", "2026-02-02"),
    ] {
        let (a, b) = (cell(head), cell(text));
        assert!(near(a[0], b[0]) && near(a[2], b[2]), "{head}: {a:?} {b:?}");
    }
    let price = cell("9.25 €");
    assert!(
        label(&s, "9.25 €").x > price[0] + price[2] / 3.0,
        "at the end"
    );
    // Another set of columns.
    s.ui_mut().page.columns[2].hidden = true;
    s.ui_mut().page.columns[4].hidden = false;
    s.update();
    assert_eq!(lines(&s, "usual")[1], ["No.", "Name", "Made", "New"]);
    // The row that was clicked is told by its place in the store.
    s.click("Name");
    let name = lines(&s, "usual")[2][1].clone();
    s.click(&name);
    let at = s.ui().page.parts.iter().position(|p| p.name == name);
    assert_eq!(s.ui().page.said, format!("opened {}", at.unwrap()));
}

#[test]
fn data_table_sorts() {
    let mut s = data_table::screen();
    let ten = |s: &Screen<_>| first(s, "usual", 2, 3);
    assert_eq!(ten(&s), ["1", "2", "3"]);
    click_in(&mut s, "usual", "Price");
    let prices = |s: &Screen<data_table::UiState>| lines(s, "usual")[2][2].clone();
    assert_eq!(prices(&s), "0.75 €", "by the number, not by its text");
    click_in(&mut s, "usual", "Price");
    assert_eq!(prices(&s), "24.75 €");
    click_in(&mut s, "usual", "Price");
    assert_eq!(ten(&s), ["1", "2", "3"], "as in the store again");
    // Without regard to capitals, and 2 before 10.
    click_in(&mut s, "usual", "Name");
    let names: Vec<_> = lines(&s, "usual")[2..12]
        .iter()
        .map(|l| l[1].clone())
        .collect();
    assert_eq!(names[0], "Axle 2");
    assert_eq!(names[1], "Axle 7");
    assert_eq!(names[9], "Bolt 5");
    // By keyboard, from the head that was clicked to the next.
    s.press(NamedKey::Tab);
    s.press(NamedKey::Enter);
    assert_eq!(prices(&s), "0.75 €");
    s.press(NamedKey::Space);
    assert_eq!(prices(&s), "24.75 €");
    s.press(NamedKey::Space);
    assert_eq!(ten(&s), ["1", "2", "3"]);
    // The store keeps its own order.
    assert!(s.ui().page.parts.windows(2).all(|w| w[0].id < w[1].id));
    // Where it starts.
    assert_eq!(first(&s, "many", 1, 1), ["27"], "{:?}", lines(&s, "many"));
}

#[test]
fn data_table_sorts_only_up_and_down() {
    let mut s = data_table::screen();
    s.ui_mut().page.at = 1.0;
    s.update();
    let by = |s: &Screen<data_table::UiState>| (s.ui().page.by.clone(), s.ui().page.down);
    click_in(&mut s, "bound", "No.");
    assert_eq!(by(&s), ("id".into(), true), "downwards first");
    assert_eq!(first(&s, "bound", 1, 2), ["43", "38"]);
    click_in(&mut s, "bound", "No.");
    assert_eq!(by(&s), ("id".into(), false));
    click_in(&mut s, "bound", "No.");
    assert_eq!(by(&s), ("id".into(), true), "never unsorted");
    // From outside too.
    s.ui_mut().page.by = "name".into();
    s.ui_mut().page.down = false;
    s.update();
    assert_eq!(lines(&s, "bound")[1][1], "gear 3");
}

#[test]
fn data_table_filters() {
    let mut s = data_table::screen();
    click_in(&mut s, "usual", "10");
    s.press(NamedKey::Escape);
    s.reader_press("Next page");
    assert!(s.shows("11-20 of 43"), "{:?}", s.texts());
    s.ui_mut().page.search = "GEAR".into();
    s.update();
    assert!(s.shows("1-9 of 9"), "on the first page: {:?}", s.texts());
    s.ui_mut().page.search = "24.7".into();
    s.update();
    assert_eq!(lines(&s, "usual")[2][2], "24.75 €", "what is shown counts");
    s.ui_mut().page.search = "zzz".into();
    s.update();
    assert!(lines(&s, "usual").contains(&vec!["Nothing found".to_string()]));
    assert_eq!(lines(&s, "none"), [["No such part"]]);
    assert!(s.shows("Not one <zzz>"));
    s.ui_mut().page.search.clear();
    s.update();
    assert_eq!(lines(&s, "none"), [["No parts"]]);
    assert_eq!(
        lines(&s, "silent").len(),
        2,
        "head and bottom: {:?}",
        lines(&s, "silent")
    );
}

#[test]
fn data_table_pages() {
    let mut s = data_table::screen();
    let ids = |s: &Screen<_>| first(s, "usual", 2, 2);
    s.reader_press("Next page");
    assert_eq!(ids(&s), ["11", "12"]);
    s.reader_press("Last page");
    assert_eq!(ids(&s), ["41", "42"]);
    assert!(s.shows("41-43 of 43"));
    assert!(s.read_out().contains("\"Next page\", disabled"));
    s.reader_press("Previous page");
    assert_eq!(ids(&s), ["31", "32"]);
    s.reader_press("First page");
    assert_eq!(ids(&s), ["1", "2"]);
    // Rows that go away take the page with them.
    s.reader_press("Last page");
    s.ui_mut().page.parts.truncate(15);
    s.update();
    assert_eq!(ids(&s), ["11", "12"]);
    // Another number of rows, by mouse.
    click_in(&mut s, "usual", "10");
    s.click("25");
    assert!(s.shows("1-15 of 15"), "{:?}", s.texts());
    click_in(&mut s, "usual", "25");
    s.click("All");
    assert_eq!(lines(&s, "usual").len(), 2 + 15 + 1);
}

#[test]
fn data_table_bound_and_in_the_order_of_the_store() {
    let mut s = data_table::screen();
    // Nine rows by the store's order, five on a page, this is the second.
    assert_eq!(first(&s, "bound", 1, 4), ["18", "13", "8", "3"]);
    let shown = lines(&s, "bound");
    assert_eq!(shown[5], ["Parts here", "5", "6-9 of 9"]);
    s.ui_mut().page.at = 9.0;
    s.update();
    assert_eq!(s.ui().page.at, 2.0, "there are two");
    s.ui_mut().page.many = 0.0;
    s.update();
    assert_eq!(s.ui().page.at, 1.0);
    assert_eq!(first(&s, "bound", 1, 9)[8], "3");
    s.ui_mut().page.order = vec![4, 2];
    s.update();
    assert_eq!(first(&s, "bound", 1, 2), ["5", "3"]);
}

#[test]
fn data_table_that_loads() {
    let mut s = data_table::screen();
    s.ui_mut().page.busy = true;
    s.update();
    assert!(s.read_out().contains("Loading"), "{}", s.read_out());
    assert!(s.shows("Wait a bit"));
    let before = first(&s, "bound", 1, 1);
    click_in(&mut s, "bound", "No.");
    assert_eq!(first(&s, "bound", 1, 1), before, "no clicks");
}

#[test]
fn data_table_slots() {
    let mut s = data_table::screen();
    let shown = lines(&s, "slots");
    assert_eq!(shown[0], ["Left of it", "Add"]);
    assert_eq!(shown[1], ["<No.>", "<Name>", "<Price>", "<Made>"]);
    assert_eq!(shown[2], ["1", "0: nut 1", "9.25 €", "2026-02-02"]);
    assert_eq!(shown[4], ["1 up to 2, 43, page 1 in 22"]);
    s.click("1: Axle 2");
    assert_eq!(s.ui().page.said, "opened 1");
    let shown = lines(&s, "rows");
    assert_eq!(shown[..3], [["All 43"], ["One head"], ["0 is nut 1"]]);
    assert_eq!(shown[5], ["Rows per page", "3", "1-3 of 43"]);
}

#[test]
fn heads_and_rows_that_take_no_clicks() {
    let mut s = th::screen();
    s.click("Off");
    assert!(!s.ui().page.by_size);
    s.ui_mut().page.off = false;
    s.update();
    s.click("Off");
    assert!(s.ui().page.by_size);
    let mut s = tr::screen();
    s.click("d.txt");
    assert_eq!(s.ui().page.opened, 0);
}

#[test]
fn data_table_for_readers() {
    let mut s = data_table::screen();
    let read = s.read_out();
    for part in [
        "table \"Parts\"",
        "table \"Nothing to see\"",
        "Name",
        "nut 1",
        "Rows per page, 10",
        "Next page",
    ] {
        assert!(read.contains(part), "{part}: {read}");
    }
    assert!(
        !read.contains("row, disabled"),
        "a row without clicks is no control: {read}"
    );
    click_in(&mut s, "usual", "Name");
    assert!(s.read_out().contains("Name, sorted up"), "{}", s.read_out());
    click_in(&mut s, "usual", "Name");
    assert!(s.read_out().contains("Name, sorted down"));
}

#[test]
fn data_table_on_a_phone() {
    let mut s = data_table::screen();
    s.resize(320.0, 3000.0);
    let table = by_id(&s, "usual")[0].bounds();
    assert!(table.x + table.w <= 320.0);
    // All columns keep room to be read; the rest is a swipe away.
    let made = label(&s, "Made");
    assert!(made.x > 280.0, "{}", made.x);
    let r = around(&s, "nut 1");
    s.point_at(r.rect[0] + 5.0, r.rect[1] + 5.0);
    s.wheel_sideways(300.0);
    let made = s.place_of("Made").expect("shown").x;
    assert!(made < 240.0, "{made}");
    s.check();
}

/// Clicks the checkbox left of `text` in the table with this `id`.
fn check(s: &mut Screen<data_table::UiState>, id: &str, text: &str) {
    let r = by_id(s, id)[0].bounds();
    let mut all = s.ui().texts().iter();
    let t = all.find(|t| t.text == text && r.contains(t.x + 1.0, t.y + 1.0));
    let y = t.unwrap_or_else(|| panic!("{:?}", lines(s, id))).y + 6.0;
    s.click_at(r.x + 22.0, y);
}

#[test]
fn data_table_picks_rows() {
    let mut s = data_table::screen();
    let id = "chosen_ones";
    let picked = |s: &Screen<data_table::UiState>| s.ui().page.picked.replace('\n', " ");
    check(&mut s, id, "nut 1");
    check(&mut s, id, "gear 3");
    assert_eq!(picked(&s), "1 3");
    assert_eq!(s.ui().page.said, "1 true", "the row itself isn't clicked");
    assert!(s.shows("2 selected") && s.shows("2 to go"));
    let read = s.read_out();
    assert!(read.contains("checkbox \"Select 1\", checked"), "{read}");
    check(&mut s, id, "nut 1");
    assert_eq!(picked(&s), "3");
    assert_eq!(s.ui().page.said, "1 false");
    // Kept in another order and on another page.
    click_in(&mut s, id, "No.");
    click_in(&mut s, id, "No.");
    assert_eq!(first(&s, id, 2, 1), ["43"]);
    assert_eq!(picked(&s), "3");
    // All on the page, then none of them.
    check(&mut s, id, "No.");
    assert_eq!(picked(&s), "3 43 42 41 40");
    assert_eq!(s.ui().page.said, "4 true");
    check(&mut s, id, "No.");
    assert_eq!(picked(&s), "3");
    // Half of them: a click takes the rest.
    check(&mut s, id, "42");
    assert!(s.read_out().contains("partly checked"), "{}", s.read_out());
    check(&mut s, id, "No.");
    assert_eq!(picked(&s), "3 42 43 41 40");
    // From outside.
    s.ui_mut().page.picked = "41".into();
    s.update();
    assert!(s.shows("1 selected"));
    s.ui_mut().page.picked.clear();
    s.update();
    assert!(!s.shows("0 selected"));
}

#[test]
fn data_table_picks_a_range() {
    let mut s = data_table::screen();
    let id = "chosen_ones";
    let picked = |s: &Screen<data_table::UiState>| s.ui().page.picked.replace('\n', " ");
    check(&mut s, id, "4");
    s.hold_keys(ModifiersState::SHIFT);
    check(&mut s, id, "2");
    assert_eq!(picked(&s), "4 2 3");
    check(&mut s, id, "4");
    assert_eq!(picked(&s), "", "back to where it began");
    s.hold_keys(ModifiersState::empty());
    // By keyboard, upwards. The rows are `clickable`, so each is a stop too.
    let up = |s: &mut Screen<_>, n: usize| {
        for _ in 0..n {
            s.press_with(ModifiersState::SHIFT, Key::Named(NamedKey::Tab));
        }
    };
    up(&mut s, 2);
    s.press(NamedKey::Space);
    assert_eq!(picked(&s), "3");
    up(&mut s, 4);
    s.press_with(ModifiersState::SHIFT, Key::Named(NamedKey::Space));
    assert_eq!(picked(&s), "3 1 2");
}

#[test]
fn data_table_picks_one() {
    let mut s = data_table::screen();
    // It starts with the row whose place is 2, and has no box for all.
    assert!(
        s.read_out().contains("checkbox \"Select 3\", checked"),
        "{}",
        s.read_out()
    );
    check(&mut s, "one", "Axle 2");
    let read = s.read_out();
    assert!(read.contains("checkbox \"Select 2\", checked"), "{read}");
    assert!(!read.contains("checkbox \"Select 3\", checked"), "only one");
    check(&mut s, "one", "Axle 2");
    assert!(!s.read_out().contains("checkbox \"Select 2\", checked"));
}

#[test]
fn data_table_picks_all_of_many() {
    let mut s = data_table::screen();
    check(&mut s, "many", "No.");
    assert!(s.shows("43 selected"));
    check(&mut s, "many", "Axle 27");
    assert!(s.shows("42 selected"));
}

#[test]
fn data_table_as_cards() {
    let mut s = data_table::screen();
    // 968 wide less its padding, and each at least 300.
    let list = by_id(&s, "cards")[0].rect;
    let shown = lines(&s, "cards");
    assert_eq!(shown[0], ["Select all", "Sort by"]);
    assert_eq!(shown[1], ["1", "2", "3"], "three beside each other");
    assert_eq!(
        shown[2][..2],
        ["Name", "name = nut 1"],
        "the No. is the title"
    );
    assert!(list[2] > 900.0);
    // A click opens it, its checkbox picks it.
    click_in(&mut s, "cards", "name = Axle 2");
    assert!(s.shows("opened 1"));
    click_in(&mut s, "cards", "3");
    assert_eq!(s.ui().page.picked, "3");
    assert!(s.shows("1 true"));
    click_in(&mut s, "cards", "Select all");
    assert_eq!(s.ui().page.picked, "3\n1\n2\n4");
    s.check();
}

#[test]
fn data_table_cards_are_sorted_by_a_menu() {
    let mut s = data_table::screen();
    let top = |s: &Screen<_>| lines(s, "cards")[1].clone();
    s.reader_press("Sort by");
    s.press(NamedKey::End);
    s.press(NamedKey::ArrowUp);
    s.press(NamedKey::Enter);
    assert_eq!(top(&s)[0], "19", "0.75 €: {:?}", lines(&s, "cards"));
    let heard = s.read_out();
    assert!(heard.contains("Sort by, Price, sorted up"), "{heard}");
    s.reader_press("Sort by, Price, sorted up");
    let menu = s.texts();
    assert!(!menu.contains(&"New"), "hidden: {menu:?}");
    s.press(NamedKey::Escape);
    assert_eq!(top(&s)[0], "19");
}

#[test]
fn data_table_turns_into_cards_where_it_is_narrow() {
    let mut s = data_table::screen();
    assert_eq!(first(&s, "either", 0, 2), ["No.", "1"]);
    s.ui_mut().page.room = 40.0;
    s.update();
    assert_eq!(first(&s, "either", 0, 1), ["Sort by"]);
    assert_eq!(
        first(&s, "either", 1, 2),
        ["card of nut 1 0 false", "card of Axle 2 1 false"]
    );
    s.ui_mut().page.room = 52.0;
    s.update();
    assert_eq!(
        first(&s, "either", 0, 2),
        ["No.", "1"],
        "from there on a table"
    );
    s.check();
}

#[test]
fn data_table_rows_open() {
    let mut s = data_table::screen();
    let rows = |s: &Screen<_>| first(s, "folds", 1, 5);
    assert_eq!(rows(&s), ["1", "2", "3", "4", "Rows per page"]);
    let fold = |s: &mut Screen<data_table::UiState>, text: &str| {
        let r = by_id(s, "folds")[0].bounds();
        let mut all = s.ui().texts().iter();
        let t = all.find(|t| t.text == text && r.contains(t.x + 1.0, t.y + 1.0));
        let y = t.expect("no such row").y + 7.0;
        s.click_at(r.x + 24.0, y);
    };
    fold(&mut s, "2");
    assert_eq!(s.ui().page.open, "2");
    assert_eq!(rows(&s), ["1", "2", "more of Axle 2 1", "3", "4"]);
    let heard = s.read_out();
    assert!(heard.contains("button \"Details of 2\", open"), "{heard}");
    assert!(!s.shows("opened 1"), "that is no click on the row");
    // One at a time, and the same again closes it.
    fold(&mut s, "4");
    assert_eq!(rows(&s), ["1", "2", "3", "4", "more of Cog 4 3"]);
    fold(&mut s, "4");
    assert_eq!(rows(&s), ["1", "2", "3", "4", "Rows per page"]);
    assert_eq!(s.ui().page.open, "");
    // Two that the store opens; the checkbox beside it works.
    s.ui_mut().page.open = "1\n3".into();
    s.update();
    assert_eq!(
        rows(&s),
        ["1", "more of nut 1 0", "2", "3", "more of gear 3 2"]
    );
    let r = by_id(&s, "folds")[0].bounds();
    let three = label(&s, "more of gear 3 2").y - 26.0;
    s.click_at(r.x + 54.0, three);
    assert_eq!(s.ui().page.picked, "3");
    // A card opens too: its key is its place without a `row-key`.
    assert!(lines(&s, "about")
        .iter()
        .any(|l| l.contains(&"about Axle 2".to_string())));
}

#[test]
fn data_table_columns_are_chosen() {
    let mut s = data_table::screen();
    // The menu lies over the table at its right side.
    let head = |s: &Screen<data_table::UiState>| {
        let title = label(s, "Chooser").y;
        let all = s.ui().texts().iter();
        let all = all.filter(|t| (30.0..70.0).contains(&(t.y - title)) && t.x < 800.0);
        let all = all.map(|t| (t.x, t.text.to_string()));
        let mut all: Vec<_> = all.filter(|t| t.1.is_ascii() && !t.1.is_empty()).collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        all.into_iter().map(|t| t.1).collect::<Vec<_>>()
    };
    assert_eq!(head(&s), ["No.", "Name", "Price", "Made"]);
    s.resize(1000.0, 1000.0);
    s.point_at(5.0, 500.0);
    let title = |s: &Screen<_>| s.labels().iter().find(|t| t.text == "Chooser").map(|t| t.y);
    s.wheel(title(&s).expect("its title") - 100.0);
    s.reader_press("Columns");
    s.wait(1.0);
    // Its menu is at the right side.
    let pick = |s: &mut Screen<data_table::UiState>, name: &str| {
        let mut all = s.labels().iter();
        let t = all.find(|t| t.text == name && t.x > 700.0 && t.y > 0.0 && t.y < 1000.0);
        let (x, y) = t.map(|t| (t.x + 3.0, t.y + 6.0)).expect("no such choice");
        s.click_at(x, y);
    };
    pick(&mut s, "Name");
    assert_eq!(s.ui().page.visible, "id,price,made");
    assert_eq!(
        head(&s)[..3],
        ["No.", "Price", "Made"],
        "and the menu stays"
    );
    pick(&mut s, "No.");
    pick(&mut s, "Made");
    assert_eq!(s.ui().page.visible, "price");
    pick(&mut s, "Price");
    assert_eq!(s.ui().page.visible, "price", "the last one stays");
    pick(&mut s, "New");
    assert_eq!(
        s.ui().page.visible,
        "price,new",
        "one that is hidden at first"
    );
    s.press(NamedKey::Escape);
    assert_eq!(head(&s), ["Price", "New"]);
    // Only what shows is searched.
    s.ui_mut().page.search = "2026-02-02".into();
    s.update();
    assert!(lines(&s, "chooser").iter().any(|l| l[0] == "Nothing found"));
    s.ui_mut().page.search = String::new();
    s.ui_mut().page.visible = "made, new".into();
    s.update();
    assert_eq!(head(&s), ["Made", "New"]);
}

#[test]
fn data_table_from_a_server() {
    let mut s = data_table::screen();
    let page = |s: &Screen<data_table::UiState>| (s.ui().page.asked.clone(), s.ui().page.requests);
    assert_eq!(page(&s), ("1 5  false ".into(), 1), "asks by itself, once");
    assert_eq!(first(&s, "server", 1, 5), ["1", "2", "3", "4", "5"]);
    assert_eq!(lines(&s, "server")[6].last().unwrap(), "1-5 of 43");
    // The heads sort, on the server.
    click_in(&mut s, "server", "No.");
    click_in(&mut s, "server", "No.");
    assert_eq!(page(&s), ("1 5 id true ".into(), 3));
    assert_eq!(first(&s, "server", 1, 2), ["43", "42"], "as they come");
    // The last page has fewer.
    let last = |s: &mut Screen<data_table::UiState>, n: f32| {
        let r = by_id(s, "server")[0].bounds();
        s.click_at(r.x + r.w - n, r.y + r.h - 24.0);
    };
    last(&mut s, 28.0);
    assert_eq!(page(&s), ("9 5 id true ".into(), 4));
    assert_eq!(first(&s, "server", 1, 4)[..3], ["3", "2", "1"]);
    assert_eq!(lines(&s, "server")[4].last().unwrap(), "41-43 of 43");
    // A filter goes back to page 1, with one request.
    s.ui_mut().page.search = "4".into();
    s.update();
    assert_eq!(page(&s), ("1 5 id true 4".into(), 5));
    assert_eq!(first(&s, "server", 1, 2), ["43", "42"]);
}

/// The labels that show in box `id`, where they are drawn from its corner.
fn drawn_in(s: &Screen<data_table::UiState>, id: &str) -> Vec<(String, f32, f32)> {
    let all = s.ui().meta().box_ids.iter().zip(s.drawn());
    let mut own = all.filter(|(b, _)| **b == Some(id));
    let r = own.next().expect("no such box").1.bounds();
    let all = s.labels().iter().filter(|t| r.contains(t.x, t.y));
    let all = all.filter(|t| {
        let clip = t.clip.is_none_or(|c| c.contains(t.x + 1.0, t.y + 5.0));
        clip && !t
            .text
            .starts_with(|c: char| ('\u{e000}'..'\u{f8ff}').contains(&c))
    });
    all.map(|t| (t.text.to_string(), t.x - r.x, t.y - r.y))
        .collect()
}

#[test]
fn data_table_head_and_column_stay() {
    let mut s = data_table::screen();
    let of = |s: &Screen<_>, text: &str| {
        let all = drawn_in(s, "hole");
        let t = all.iter().find(|t| t.0 == text);
        t.map(|t| (t.1, t.2))
    };
    let hole = by_id(&s, "hole")[0].rect;
    s.point_at(hole[0] + 200.0, hole[1] + 150.0);
    let head = of(&s, "No.").unwrap();
    let cell = of(&s, "1").unwrap();
    assert!(near(head.0, cell.0));
    s.wheel(200.0);
    let now = of(&s, "No.").unwrap();
    assert!(now.1 < head.1 + 9.0, "{now:?} was {head:?}");
    assert!(now.1 >= 8.0, "below `sticky-top`");
    assert_eq!(of(&s, "1"), None, "gone by");
    let six = of(&s, "6").unwrap();
    let price = of(&s, "Price").unwrap();
    s.wheel_sideways(60.0);
    assert_eq!(of(&s, "6"), Some(six), "the first column stays");
    assert_eq!(of(&s, "No."), Some(now), "and its head");
    let moved = of(&s, "Price").unwrap();
    assert!(near(moved.0, price.0 - 60.0), "{moved:?} was {price:?}");
    s.check();
    // The checkboxes stay too, and take their clicks.
    s.click_at(hole[0] + 24.0, hole[1] + six.1 + 7.0);
    let heard = s.read_out();
    let six: Vec<_> = heard
        .lines()
        .filter(|l| l.contains("\"Select 6\""))
        .collect();
    assert!(six.iter().any(|l| l.contains(", checked")), "{six:?}");
}

type Edits = Screen<popup_edit::UiState>;

/// The button that shows `text`: the first one.
fn open(s: &mut Edits, text: &str) {
    s.click(text);
    s.wait(0.5);
}

/// Replaces what is in the field that has the keyboard.
fn retype(s: &mut Edits, text: &str) {
    s.press_with(ModifiersState::CONTROL, Key::Character("a".into()));
    s.press(NamedKey::Backspace);
    s.type_text(text);
}

#[test]
fn popup_edit_saves_with_enter() {
    let mut s = popup_edit::screen();
    assert!(!s.shows("Its name"));
    open(&mut s, "Bolt");
    assert!(s.shows("Its name") && s.shows("Name") && s.shows("Short"));
    assert!(s.ui().focused_input().is_some(), "can be typed in at once");
    s.type_text("s");
    assert_eq!(s.ui().page.name, "Bolt", "not yet");
    s.press(NamedKey::Enter);
    assert_eq!(
        (&*s.ui().page.name, &*s.ui().page.said),
        ("Bolts", "Bolt > Bolts;")
    );
    assert!(!s.shows("Its name"));
    // Not `save` if it is the same.
    open(&mut s, "Bolts");
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.said, "Bolt > Bolts;no;");
    s.check();
}

#[test]
fn popup_edit_cancels_and_gives_the_focus_back() {
    let mut s = popup_edit::screen();
    // By keyboard: Enter opens it, Esc closes it, and Enter opens it again.
    s.press(NamedKey::Tab);
    s.press(NamedKey::Enter);
    assert!(s.shows("Its name"));
    s.type_text("xx");
    s.press(NamedKey::Escape);
    assert!(!s.shows("Its name"));
    assert_eq!((&*s.ui().page.name, &*s.ui().page.said), ("Bolt", "no;"));
    s.press(NamedKey::Enter);
    assert!(s.shows("Its name"), "the focus is where it was");
    // What was typed the last time is forgotten.
    s.type_text("y");
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.name, "Bolty");
    s.press(NamedKey::Enter);
    assert!(s.shows("Its name"), "after saving too");
    // A click outside.
    s.type_text("zz");
    s.click_at(5.0, 5.0);
    assert!(!s.shows("Its name"));
    assert_eq!(s.ui().page.name, "Bolty");
}

#[test]
fn popup_edit_looks_at_the_rules() {
    let mut s = popup_edit::screen();
    open(&mut s, "Bolt");
    retype(&mut s, "ab");
    s.press(NamedKey::Enter);
    assert!(s.shows("Its name"), "stays open");
    assert!(s.shows("At least 3 characters"), "{:?}", s.texts());
    assert_eq!(s.ui().page.name, "Bolt");
    s.type_text("cdefghijklmnop");
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.name, "abcdefghijkl", "12 at most");
    // The next time nothing is wrong at first.
    open(&mut s, "abcdefghijkl");
    assert!(!s.shows("At least 3 characters"));
}

#[test]
fn popup_edit_saves_by_itself() {
    let mut s = popup_edit::screen();
    open(&mut s, "In Oslo");
    retype(&mut s, "Bergen");
    s.click_at(5.0, 5.0);
    assert!(!s.shows("City"));
    assert_eq!(s.ui().page.city, "Bergen");
    open(&mut s, "In Bergen");
    retype(&mut s, "");
    s.click_at(5.0, 5.0);
    assert!(s.shows("City"), "not with something wrong");
    assert_eq!(s.ui().page.city, "Bergen");
    s.press(NamedKey::Escape);
    assert!(!s.shows("City"));
    assert_eq!(s.ui().page.city, "Bergen", "Esc doesn't save");
}

#[test]
fn popup_edit_has_buttons_and_lines() {
    let mut s = popup_edit::screen();
    open(&mut s, "Nothing yet");
    s.type_text("one\ntwo");
    s.click("Leave");
    assert_eq!(s.ui().page.note, "");
    assert!(!s.shows("Leave"));
    open(&mut s, "Nothing yet");
    s.type_text("one\ntwo");
    s.click("Keep");
    assert_eq!(s.ui().page.note, "one\ntwo");
    assert!(!s.shows("Keep"));
    // `persistent`: only its buttons close it, or Enter.
    open(&mut s, "1");
    // It moves with its value to the other side.
    let at = |s: &Edits| (label(s, "Code").x, label(s, "Cancel").x);
    let left = at(&s);
    s.ui_mut().page.side = "right".into();
    s.update();
    assert_eq!(at(&s), (left.0 + 40.0, left.1 + 40.0));
    s.ui_mut().page.side = "center".into();
    s.update();
    assert_eq!(at(&s), (left.0 + 20.0, left.1 + 20.0));
    s.type_text("2");
    s.click_at(5.0, 5.0);
    s.press(NamedKey::Escape);
    assert!(s.shows("Cancel"));
    s.click("Set");
    assert_eq!(s.ui().page.code, "12");
    // `disable`.
    open(&mut s, "Fixed");
    assert_eq!(s.count("Fixed"), 1);
    // A field of the app's own.
    open(&mut s, "2");
    s.click("More");
    s.click("More");
    assert_eq!(s.ui().page.stars, "2");
    s.click_at(5.0, 5.0);
    assert!(!s.shows("Stars"));
    assert_eq!(s.ui().page.stars, "2", "canceled");
}

#[test]
fn popup_edit_in_a_table_and_in_a_form() {
    let mut s = popup_edit::screen();
    open(&mut s, "Part 2");
    s.type_text("b");
    s.press(NamedKey::Enter);
    let names = |s: &Edits| {
        let all = s.ui().page.parts.iter();
        all.map(|p| p.name.clone()).collect::<Vec<_>>()
    };
    assert_eq!(names(&s), ["Part 1", "Part 2b", "Part 3"]);
    open(&mut s, "Part 3");
    retype(&mut s, "");
    s.press(NamedKey::Enter);
    assert!(s.shows("Part's name"), "its rule");
    s.press(NamedKey::Escape);
    assert_eq!(names(&s)[2], "Part 3");
    // At the right, as its column.
    assert!(label(&s, "4.5").x > label(&s, "Price").x - 30.0);
    open(&mut s, "4.5");
    retype(&mut s, "7.25");
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.parts[2].price, 7.25);
    // The form around one is not sent by Enter, and doesn't need it to be
    // right.
    open(&mut s, "Inner 1");
    s.type_text("3");
    s.press(NamedKey::Enter);
    assert_eq!((&*s.ui().page.code, s.ui().page.sent), ("13", 0));
    s.click("Send");
    assert_eq!(s.ui().page.sent, 0, "its own field is empty");
}
