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
    assert_eq!(s.texts(), ["One", "Two", "Three", "Four", "Five"]);
    assert_eq!(by_id(&s, "bordered")[0].extra[0], 1.0);
    let drawn = |b: &&ruvi::BoxInstance| b.bg_color_start[3] > 0.0 || b.extra[0] > 0.0;
    let drawn = s.ui().boxes().iter().filter(drawn).count();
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
