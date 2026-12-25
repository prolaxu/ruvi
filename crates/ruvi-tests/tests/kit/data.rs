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
