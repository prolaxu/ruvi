use super::*;

page!(tree_item, "tree-item");
page!(list, "list");
page!(item, "item");
page!(item_section, "item-section");
page!(item_label, "item-label");
page!(expansion_item, "expansion-item");

#[test]
fn list() {
    let s = list::screen();
    assert_eq!(s.texts()[..5], ["One", "Two", "Three", "Four", "Five"]);
    assert_eq!(by_id(&s, "bordered")[0].extra[0], 1.0);
    let drawn = |b: &&ruvi::BoxInstance| b.bg_color_start[3] > 0.0 || b.extra[0] > 0.0;
    // Up to the first item of the lists after them.
    let six = s
        .ui()
        .boxes()
        .iter()
        .position(|b| *b == by_id(&s, "both")[0]);
    let drawn = s
        .ui()
        .boxes()
        .iter()
        .take(six.expect("a list"))
        .filter(drawn)
        .count();
    assert_eq!(drawn, 2, "a plain list draws nothing");
    let (two, three) = (label(&s, "Two"), label(&s, "Three"));
    let gap = three.y - two.y - two.size * 1.3;
    assert!(near(gap, 16.0 + 8.0), "padding: {gap}");
    let (four, five) = (label(&s, "Four"), label(&s, "Five"));
    assert!(near(five.y - four.y - four.size * 1.3, 1.0), "a line apart");
    let line = by_id(&s, "ruled")[0].bg_color_start;
    assert_eq!(line, list::colors::LINE, "seen through the gap");
}

#[test]
fn list_borders_and_lines_are_not_covered() {
    let s = list::screen();
    let rect = |id: &str| by_id(&s, id)[0].rect;
    let [x, y, w, h] = rect("both");
    let (six, seven) = (rect("six"), rect("seven"));
    assert_eq!((six[0], six[2]), (x + 1.0, w - 2.0), "beside the border");
    assert_eq!(six[1], y + 9.0, "the border and the padding");
    assert_eq!(seven[1], six[1] + six[3] + 1.0, "a line apart");
    assert_eq!(seven[1] + seven[3] + 9.0, y + h);
    // What is over and under them isn't the color of the line.
    let own = s.ui().boxes().iter();
    let own = own.filter(|b| b.bg_color_start == list::colors::SURFACE && b.rect[3] == 8.0);
    let own: Vec<f32> = own.map(|b| b.rect[1]).collect();
    assert_eq!(own, [y + 1.0, y + h - 9.0]);
    let (eight, nine) = (rect("eight"), rect("nine"));
    assert!(
        eight[3] < nine[3],
        "dense, but for the one that says it isn't"
    );
}

#[test]
fn list_of_thousands() {
    let mut s = list::screen();
    let first = label(&s, "Line 0");
    let (x, y) = (first.x + 5.0, first.y + 5.0);
    s.point_at(x, y);
    s.wheel(40.0 * 4000.0);
    assert!(s.shows("Line 4001") && !s.shows("Line 1"));
    s.click("Line 4002");
    assert_eq!(s.ui().page.picked, "Line 4002");
}

#[test]
fn item() {
    let mut s = item::screen();
    s.click("Inbox");
    assert_eq!(s.ui().page.opened, 1);
    assert_eq!(around(&s, "Inbox").bg_color_start, item::colors::SURFACE);
    let active = around(&s, "Active").bg_color_start;
    let tint = |c| ruvi::color::mix(item::colors::SURFACE, c, 0.14);
    let same = |a: [f32; 4], b: [f32; 4]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.01);
    assert!(same(active, tint(item::colors::PRIMARY)), "{active:?}");
    assert_eq!(active[3], 1.0, "a list's lines don't shine through");
    let hot = around(&s, "Hot");
    assert!(same(hot.bg_color_start, tint(item::colors::NEGATIVE)));
    assert!(hot.rect[3] < around(&s, "Active").rect[3], "dense");
    // In a drawer of icons: the text is past its edge, on one line.
    let (strip, whole) = (by_id(&s, "strip")[0].rect, by_id(&s, "whole")[0].rect);
    assert_eq!((strip[2], strip[3]), (41.0, whole[3]));
    assert!(label(&s, "Some words").x > strip[0] + 48.0);
    assert_eq!(label(&s, "Without").x, label(&s, "With one").x, "inset");
    assert_eq!(label(&s, "Small without").x, label(&s, "Small one").x);
    let out = s.read_out();
    assert!(
        out.contains("listitem, selected\n  text \"Active\""),
        "{out}"
    );
    assert!(out.contains("button \"Inbox\""), "clickable: {out}");
}

#[test]
fn item_with_keys_and_disabled() {
    use ruvi::NamedKey;
    let mut s = item::screen();
    s.press(NamedKey::Tab);
    s.press(NamedKey::Enter);
    s.press(NamedKey::Tab);
    s.press(NamedKey::Space);
    assert_eq!(s.ui().page.opened, 11);
    s.ui_mut().page.off = true;
    s.update();
    s.click("Sent");
    s.press(NamedKey::Tab);
    s.press(NamedKey::Tab);
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.opened, 12, "only the first one is left");
}

#[test]
fn item_section() {
    let s = item_section::screen();
    let (main, side) = (label(&s, "Main").x, label(&s, "Side").x);
    assert!(
        near(main, 32.0) && side > 250.0,
        "avatar and side only take what they need: {main} {side}"
    );
    assert_eq!(by_id(&s, "face")[0].rect[0], 0.0);
    let (thin, wide) = (
        label(&s, "After a thin one").x,
        label(&s, "After a wide one").x,
    );
    assert_eq!((thin, wide), (28.0, 28.0), "whatever is in front");
    assert_eq!(by_id(&s, "thin")[0].rect[0], 10.0, "in the middle");
    assert!(label(&s, "Top").y < label(&s, "Middle").y - 20.0);
}

#[test]
fn item_label() {
    let s = item_label::screen();
    let (normal, small, head) = (
        label(&s, "Normal"),
        label(&s, "Small"),
        label(&s, "Heading"),
    );
    assert!(small.size < normal.size && head.size < normal.size);
    assert_eq!(small.color, item_label::colors::MUTED);
    assert!(head.weight > normal.weight);
    assert!(s.shows("OVER"), "{:?}", s.texts());
    // Each is right over the next.
    let y = |start: &str| {
        let mut all = s.ui().texts().iter();
        all.find(|t| t.text.starts_with(start)).expect("shown").y
    };
    let line = 14.0 * 1.3;
    assert!(y("other") - y("some") > 2.5 * line, "as many as it takes");
    assert!(near(y("more") - y("other"), line), "one line");
    assert!(near(y("last") - y("more"), 2.0 * line), "two");
}

#[test]
fn expansion_item() {
    let mut s = expansion_item::screen();
    assert!(s.shows("More") && !s.shows("Inside one"));
    s.click("First");
    assert!(
        s.shows("Inside one") && !s.shows("Inside two"),
        "each on its own"
    );
    s.click("First");
    assert!(!s.shows("Inside one"));
}

#[test]
fn expansion_item_with_a_model() {
    let mut s = expansion_item::screen();
    s.click("Model");
    assert!(s.shows("Inside model") && s.ui().page.on);
    assert_eq!(label(&s, "Inside model").x, label(&s, "Model").x, "inset");
    s.ui_mut().page.on = false;
    s.update();
    assert!(!s.shows("Inside model"), "the page closes it");
    s.click("A");
    assert!(s.shows("Inside a"));
    s.click("B");
    assert!(s.shows("Inside b") && !s.shows("Inside a"), "one at a time");
    s.click("B");
    assert_eq!(s.ui().page.at, "");
    assert!(s.shows("Inside started"), "default-opened");
    s.click("Started");
    assert!(!s.shows("Inside started"));
    s.click("Own header");
    assert!(s.shows("Inside own"));
}

#[test]
fn expansion_item_with_keys_readers_and_disabled() {
    use ruvi::NamedKey;
    let mut s = expansion_item::screen();
    s.press(NamedKey::Tab);
    s.press(NamedKey::Enter);
    assert!(s.shows("Inside one"));
    let out = s.read_out();
    assert!(out.contains("button \"First More\", open"), "{out}");
    assert!(out.contains("button \"Second\", closed"), "{out}");
    s.press(NamedKey::Space);
    assert!(!s.shows("Inside one"));
    s.ui_mut().page.off = true;
    s.update();
    s.click("Maybe");
    assert!(!s.shows("Inside maybe"));
    s.ui_mut().page.off = false;
    s.update();
    s.reader_press("Maybe");
    assert!(s.shows("Inside maybe"));
}

#[test]
fn tree_item() {
    let mut s = tree_item::screen();
    let file = |name: &str| tree_item::File {
        name: name.into(),
        level: 0,
        open: false,
        leaf: false,
    };
    s.ui_mut().files.shown = vec![file("src"), file("docs")];
    s.update();
    s.click("src");
    assert_eq!(s.ui().files.picked, 0);
    assert!(!s.shows("main.rs"), "the row only picks it");
    assert_eq!(label(&s, "src").color, tree_item::colors::PRIMARY);
    let y = label(&s, "src").y + 5.0;
    s.click_at(12.0, y);
    assert!(s.shows("main.rs"), "the arrow opens it");
    let indent = label(&s, "main.rs").x - label(&s, "src").x;
    assert!(near(indent, 18.0), "{indent}");
    s.click_at(12.0, y);
    assert!(!s.shows("main.rs"));
}

#[test]
fn tree_item_with_keys() {
    use ruvi::NamedKey;
    let mut s = tree_item::screen();
    let file = |name: &str, leaf| tree_item::File {
        name: name.into(),
        level: 0,
        open: false,
        leaf,
    };
    s.ui_mut().files.shown = vec![file("src", false), file("docs", true)];
    s.update();
    s.press(NamedKey::Tab);
    s.press(NamedKey::ArrowLeft);
    assert!(!s.shows("main.rs"), "it is closed already");
    s.press(NamedKey::ArrowRight);
    assert!(s.shows("main.rs"));
    s.press(NamedKey::ArrowRight);
    assert!(s.shows("main.rs"), "and now it is open");
    s.press(NamedKey::ArrowLeft);
    assert!(!s.shows("main.rs"));
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().files.picked, 0);
}

#[test]
fn tree_item_looks_and_disabled() {
    let mut s = tree_item::screen();
    assert_eq!(by_id(&s, "small")[0].rect[3], 24.0, "dense");
    assert_eq!(label(&s, "Small").color, tree_item::colors::NEGATIVE);
    let icon = s.ui().texts().iter();
    let icon = icon.filter(|t| t.color == tree_item::colors::WARNING);
    assert_eq!(icon.count(), 1, "the icon's color");
    let y = label(&s, "Off").y + 5.0;
    s.click("Off");
    s.click_at(12.0, y);
    assert_eq!(s.ui().files.gone, 0);
    let out = s.read_out();
    assert!(out.contains("treeitem \"Small\", selected"), "{out}");
    s.resize(320.0, 800.0);
    s.check();
    let deep = by_id(&s, "deep")[0].rect;
    assert_eq!(deep[2], 320.0, "a long name is cut short");
}
