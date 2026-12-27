use super::*;
use ruvi::NamedKey;

page!(tree_item, "tree-item");
page!(list, "list");
page!(item, "item");
page!(item_section, "item-section");
page!(item_label, "item-label");
page!(expansion_item, "expansion-item");
page!(infinite_scroll, "infinite-scroll");
page!(slide_item, "slide-item");
page!(pull_to_refresh, "pull-to-refresh");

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
fn item_with_a_link() {
    let mut s = item::screen();
    s.ui_mut().page.site = "tel:123".into();
    s.update();
    let ids = s.ui().meta().box_ids;
    let i = ids.iter().position(|b| *b == Some("site")).unwrap();
    s.leave();
    s.wait(1.0);
    let before = s.drawn()[i].bg_color_start;
    s.click("Website");
    assert_eq!(s.opened_url().as_deref(), Some("tel:123"));
    assert!(s.read_out().contains("link \"Website\""));
    s.hover("Website");
    s.wait(1.0);
    assert_ne!(s.drawn()[i].bg_color_start, before, "it can be clicked");
}

#[test]
fn item_to_a_page() {
    let mut s = item::screen();
    s.ui_mut().page.help = true;
    s.update();
    let ids = s.ui().meta().box_ids;
    let i = ids.iter().position(|b| *b == Some("help")).unwrap();
    s.leave();
    s.wait(1.0);
    let before = s.drawn()[i].bg_color_start;
    s.click("Help");
    s.leave();
    s.wait(1.0);
    assert_eq!(s.ui().route.path, "/help");
    let open = s.drawn()[i].bg_color_start;
    assert_ne!(open, before, "marked while it is open");
    // Also while a page below it is.
    s.ui_mut().route.go("/help/keys");
    s.update();
    s.wait(1.0);
    assert_eq!(s.drawn()[i].bg_color_start, open);
    s.ui_mut().route.back();
    s.ui_mut().route.back();
    s.update();
    s.wait(1.0);
    assert_eq!(s.drawn()[i].bg_color_start, before);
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

#[test]
fn a_row_with_a_clip_of_its_own_keeps_the_corners_of_the_list() {
    let mut s = slide_item::screen();
    let (x, y) = middle(&s, "In a list");
    s.hold((x + 200.0, y), (x, y));
    s.wait(1.0);
    let list = by_id(&s, "round")[0].rect;
    let red = |b: &&ruvi::BoxInstance| b.bg_color_start == [1.0, 0.0, 0.0, 1.0];
    let row = s.drawn().iter().rfind(red).expect("the action");
    assert!(
        row.extra[1] >= 10.0 && near(row.clip[3], list[3] - 2.0),
        "{:?}",
        row.clip
    );
}

/// The first and the last line that shows in the `<scroll>` with this `id`,
/// and how far under its top the first is.
fn shown(s: &Screen<infinite_scroll::UiState>, id: &str) -> (String, String, f32) {
    let r = by_id(s, id)[0].bounds();
    let all = s.labels().iter().filter(|t| !t.text.is_empty());
    let whole = |t: &&ruvi::TextLabel| t.clip.is_some_and(|c| c.contains(t.x + 1.0, t.y + 9.0));
    let mut all: Vec<_> = all
        .filter(|t| r.contains(t.x + 1.0, t.y + 9.0) && whole(t))
        .collect();
    all.sort_by(|a, b| a.y.total_cmp(&b.y));
    let (a, b) = (all.first().expect("a line"), all.last().expect("a line"));
    (a.text.to_string(), b.text.to_string(), a.y - r.y)
}

fn over(s: &mut Screen<infinite_scroll::UiState>, id: &str) {
    let r = by_id(s, id)[0].bounds();
    s.point_at(r.x + 50.0, r.y + 50.0);
}

#[test]
fn infinite_scroll_fills_its_box_and_goes_on() {
    let mut s = infinite_scroll::screen();
    // 200 pixels, and 500 more: 35 lines of 20, 5 at a time.
    let page =
        |s: &Screen<infinite_scroll::UiState>| (s.ui().page.now.len(), s.ui().page.now_asked);
    s.wait(0.1);
    assert_eq!(page(&s), (35, 7), "until it is 500 pixels ahead");
    s.wait(1.0);
    assert_eq!(page(&s), (35, 7));
    over(&mut s, "now");
    s.wheel(90.0);
    s.wait(1.0);
    assert_eq!(page(&s), (40, 8));
    s.wheel(1.0e6);
    s.wait(1.0);
    let n = s.ui().page.now.len();
    assert!(n > 40 && n <= 95, "{n}");
    // With `disable` no more, and more again without.
    s.ui_mut().page.now_all = true;
    s.update();
    let n = page(&s);
    s.wheel(1.0e6);
    s.wait(1.0);
    assert_eq!(page(&s), n);
    assert_eq!(shown(&s, "now").1, format!("Line {}", n.0 - 1), "the end");
    s.ui_mut().page.now_all = false;
    s.update();
    s.wait(1.0);
    assert!(page(&s).0 > n.0);
}

#[test]
fn infinite_scroll_waits_for_an_answer() {
    let mut s = infinite_scroll::screen();
    let asked = |s: &Screen<infinite_scroll::UiState>| s.ui().page.slow_asked;
    let answer = |s: &mut Screen<infinite_scroll::UiState>, n: i32| {
        s.ui_mut().page.answer(n);
        s.update();
    };
    let spins = |s: &Screen<infinite_scroll::UiState>| {
        let r = by_id(s, "asks")[0].rect;
        r[3]
    };
    assert_eq!(asked(&s), 1);
    assert_eq!(spins(&s), 57.0, "a spinner in 16 pixels of room");
    s.wait(1.0);
    assert_eq!(asked(&s), 1, "never two at once");
    // The box isn't full yet.
    answer(&mut s, 5);
    assert_eq!(asked(&s), 2);
    // An answer with nothing new, or an error: not on and on.
    answer(&mut s, 0);
    s.wait(1.0);
    assert_eq!((asked(&s), s.ui().page.slow_loads), (2, false));
    assert_eq!(spins(&s), 100.0, "no spinner");
    s.ui_mut().page.answer(15);
    s.update();
    assert_eq!(asked(&s), 2, "400 pixels: more than 50 ahead");
    over(&mut s, "slow");
    s.wheel(160.0);
    s.wait(1.0);
    assert_eq!(asked(&s), 3, "less than 50 ahead");
    // An error again: after it was away from the end, it asks again.
    answer(&mut s, 0);
    s.wheel(-100.0);
    s.wait(1.0);
    assert_eq!(asked(&s), 3);
    s.wheel(100.0);
    s.wait(1.0);
    assert_eq!(asked(&s), 4);
    answer(&mut s, 20);
    assert_eq!(asked(&s), 4);
    // It asks earlier with a greater `offset`.
    s.ui_mut().page.offset = 1000.0;
    s.update();
    assert_eq!(asked(&s), 5);
}

#[test]
fn infinite_scroll_at_the_top_keeps_what_shows() {
    let mut s = infinite_scroll::screen();
    let asked = |s: &Screen<infinite_scroll::UiState>| s.ui().page.chat_asked;
    let answer = |s: &mut Screen<infinite_scroll::UiState>, n: i32| {
        s.ui_mut().page.answer_chat(n);
        s.update();
        s.wait(1.0);
    };
    assert_eq!(asked(&s), 1);
    assert_eq!(shown(&s, "chat").0, "Older ones come", "its own slot");
    answer(&mut s, 20);
    assert_eq!(asked(&s), 1, "once: 200 pixels are above");
    let (first, last, y) = shown(&s, "chat");
    assert_eq!(
        (&*first, &*last),
        ("Line -10", "Line -1"),
        "starts at the end"
    );
    // Up to the top, less 25 pixels: what shows is moved by its line only.
    over(&mut s, "chat");
    s.wheel(-175.0);
    s.wait(1.0);
    assert_eq!(asked(&s), 2);
    assert_eq!(
        shown(&s, "chat").0,
        "Line -19",
        "not moved by the line over it"
    );
    let before = shown(&s, "chat");
    answer(&mut s, 30);
    assert_eq!(shown(&s, "chat"), before);
    assert_eq!(asked(&s), 2);
    // Something new at the end doesn't move what is read.
    s.ui_mut().page.say("Hello".into());
    s.update();
    s.wait(1.0);
    assert_eq!(shown(&s, "chat"), before);
    // At the end it goes there.
    s.wheel(1.0e6);
    s.wait(1.0);
    assert_eq!(shown(&s, "chat").1, "Hello");
    s.ui_mut().page.say("World".into());
    s.update();
    s.wait(1.0);
    let (_, last, at) = shown(&s, "chat");
    assert_eq!((&*last, at), ("World", y));
    // The last answer comes together with `disable`.
    s.wheel(-1.0e6);
    s.wait(1.0);
    assert_eq!(asked(&s), 3);
    let before = shown(&s, "chat");
    assert_eq!(before.0, "Older ones come");
    s.ui_mut().page.chat_all = true;
    answer(&mut s, 40);
    let after = shown(&s, "chat");
    assert_eq!(after.1, before.1, "still the same line at the end");
    s.wheel(-1.0e6);
    s.wait(1.0);
    assert_eq!((asked(&s), &*shown(&s, "chat").0), (3, "Line -90"));
}

#[test]
fn infinite_scroll_at_the_top_without_loading() {
    let mut s = infinite_scroll::screen();
    assert_eq!(s.ui().page.older_asked, 1);
    assert_eq!(shown(&s, "older").1, "Older 1");
    over(&mut s, "older");
    s.wheel(-195.0);
    s.wait(1.0);
    assert_eq!(s.ui().page.older_asked, 2);
    assert_eq!(shown(&s, "older").0, "Older 20", "stays");
}

#[test]
fn infinite_scroll_in_the_page() {
    let mut s = infinite_scroll::screen();
    s.resize(600.0, 400.0);
    s.ui_mut().page.outer_on = true;
    s.update();
    s.wait(1.0);
    assert_eq!(s.ui().page.outer_asked, 0, "far below");
    s.point_at(300.0, 395.0);
    s.press(NamedKey::End);
    s.wait(2.0);
    let n = s.ui().page.outer_asked;
    assert!((1..4).contains(&n), "{n}");
    assert_eq!(s.ui().page.outer.len() as i32, n * 20);
    // Its first line shows, or is not far.
    s.press(NamedKey::End);
    s.wait(2.0);
    assert!(s.ui().page.outer_asked > n, "the keyboard gets more too");
}

/// How far the text is from the left now, as drawn.
fn drawn_x<V: ruvi::View>(s: &Screen<V>, text: &str) -> f32 {
    let mut all = s.labels().iter();
    all.find(|t| &*t.text == text).expect("shown").x
}

/// Where the middle of the text is.
pub(super) fn middle<V: ruvi::View>(s: &Screen<V>, text: &str) -> (f32, f32) {
    let r = s.place_of(text).expect(text);
    (r.x + r.w / 2.0, r.y + r.h / 2.0)
}

fn said(s: &mut Screen<slide_item::UiState>) -> Vec<String> {
    std::mem::take(&mut s.ui_mut().page.said)
}

#[test]
fn slide_item() {
    let mut s = slide_item::screen();
    s.resize(320.0, 600.0);
    let (_, y) = middle(&s, "Both");
    for mouse in [false, true] {
        let mut drag = |by: f32| {
            let x = if by > 0.0 { 20.0 } else { 300.0 };
            let (from, to) = ((x, y), (x + by, y));
            if mouse {
                s.drag_at(from, to);
            } else {
                s.swipe(from, to);
            }
            s.wait(1.0);
            assert_eq!(s.ui().page.opened, 0, "that is no click");
            said(&mut s)
        };
        assert_eq!(drag(200.0), ["left", "did left"], "mouse: {mouse}");
        assert_eq!(drag(-200.0), ["right", "did right"]);
        assert!(drag(50.0).is_empty(), "not far enough");
        assert!(drag(-50.0).is_empty());
    }
    // It goes with the pointer, over the color of that side, and goes back.
    let at = drawn_x(&s, "Both");
    s.hold((160.0, y), (220.0, y));
    s.wait(1.0);
    let by = drawn_x(&s, "Both") - at;
    assert!((50.0..=60.0).contains(&by), "{by}");
    let shows = |s: &Screen<slide_item::UiState>, c: [f32; 4]| {
        let mut all = s.drawn().iter();
        all.any(|b| b.bg_color_start == c)
    };
    assert!(shows(&s, [0.0, 1.0, 0.0, 1.0]) && !shows(&s, [1.0, 0.0, 0.0, 1.0]));
    s.let_go();
    s.wait(1.0);
    assert_eq!(drawn_x(&s, "Both"), at);
    assert!(!shows(&s, [0.0, 1.0, 0.0, 1.0]));
    // What is behind it takes no clicks.
    s.click("Both");
    s.click_at(20.0, y);
    s.click_at(300.0, y);
    assert_eq!(s.ui().page.opened, 3);
    assert!(said(&mut s).is_empty());
    // Only to the side where there is something.
    let (_, y) = middle(&s, "Only right");
    s.hold((100.0, y), (300.0, y));
    s.wait(1.0);
    assert_eq!(drawn_x(&s, "Only right"), at);
    s.let_go();
    assert!(said(&mut s).is_empty());
    s.swipe((250.0, y), (50.0, y));
    assert_eq!(said(&mut s), ["gone"]);
    s.check();
}

#[test]
fn slide_item_by_keyboard_and_reader() {
    let mut s = slide_item::screen();
    let read = s.read_out();
    for name in ["Done", "Delete", "Throw away", "Delete 3"] {
        assert!(read.contains(&format!("button \"{name}\"")), "{read}");
    }
    let at = drawn_x(&s, "Both");
    let tab = |s: &mut Screen<slide_item::UiState>| {
        s.press(NamedKey::Tab);
        s.wait(1.0);
    };
    tab(&mut s);
    assert_eq!(drawn_x(&s, "Both"), at, "on the item itself");
    tab(&mut s);
    assert!(drawn_x(&s, "Both") > at + 30.0, "its action shows");
    tab(&mut s);
    assert!(drawn_x(&s, "Both") < at - 30.0, "the other one");
    s.press(NamedKey::Enter);
    s.wait(1.0);
    assert_eq!(said(&mut s), ["right", "did right"]);
    tab(&mut s);
    assert_eq!(drawn_x(&s, "Both"), at, "and back");
    s.reader_press("Done");
    assert_eq!(said(&mut s), ["left", "did left"]);
    // Backwards as well.
    s.press_with(ruvi::ModifiersState::SHIFT, ruvi::Key::Named(NamedKey::Tab));
    s.press_with(ruvi::ModifiersState::SHIFT, ruvi::Key::Named(NamedKey::Tab));
    s.wait(1.0);
    assert!(drawn_x(&s, "Both") > at + 30.0);
    // Without any of it.
    s.ui_mut().page.off = true;
    s.update();
    s.wait(1.0);
    assert_eq!(drawn_x(&s, "Both"), at);
    let (x, y) = middle(&s, "Both");
    s.swipe((x, y), (x + 300.0, y));
    assert!(said(&mut s).is_empty());
}

#[test]
fn slide_items_in_a_list() {
    let mut s = slide_item::screen();
    s.resize(320.0, 600.0);
    let (_, y) = middle(&s, "Mail 1");
    s.swipe((250.0, y), (50.0, y));
    s.wait(1.0);
    assert!(!s.shows("Mail 1") && s.ui().page.mails.len() == 19);
    let at = drawn_x(&s, "Mail 0");
    assert_eq!(drawn_x(&s, "Mail 2"), at, "the next one is in its place");
    // Up and down still scrolls.
    s.swipe((160.0, y), (160.0, y - 60.0));
    s.wait(1.0);
    assert!(middle(&s, "Mail 2").1 < y - 20.0);
    assert_eq!(s.ui().page.mails.len(), 19);
    s.check();
}

#[test]
fn pull_to_refresh() {
    let mut s = pull_to_refresh::screen();
    let blue = |s: &Screen<pull_to_refresh::UiState>| {
        let mut all = s.drawn().iter();
        let b = all.find(|b| b.bg_color_start == [0.0, 0.0, 1.0, 1.0]);
        b.map(|b| b.rect[1])
    };
    let away = blue(&s).expect("a circle");
    assert!(away <= -40.0, "out of sight: {away}");
    for n in 1..=2 {
        match n {
            1 => s.swipe((150.0, 50.0), (150.0, 200.0)),
            _ => s.drag_at((150.0, 50.0), (150.0, 200.0)),
        }
        s.update();
        assert_eq!((s.ui().page.asked, s.ui().page.loading), (n, true));
        s.wait(1.0);
        assert!(blue(&s).unwrap() > 0.0, "it stays while that goes on");
        assert!(s.read_out().contains("Loading"));
        // Not twice.
        s.swipe((150.0, 50.0), (150.0, 200.0));
        assert_eq!(s.ui().page.asked, n);
        s.ui_mut().page.loading = false;
        s.update();
        s.wait(1.0);
        assert_eq!(blue(&s), Some(away));
    }
    // Too little, sideways and up.
    s.swipe((150.0, 50.0), (150.0, 90.0));
    s.swipe((50.0, 50.0), (250.0, 60.0));
    assert_eq!((s.ui().page.asked, s.ui().page.clicks), (2, 0));
    // In the middle of the list it scrolls.
    s.swipe((150.0, 250.0), (150.0, 50.0));
    s.wait(1.0);
    let y = s.place_of("Row 12").unwrap().y;
    s.swipe((150.0, 50.0), (150.0, 130.0));
    s.wait(1.0);
    assert!(s.place_of("Row 12").unwrap().y > y + 50.0);
    assert_eq!(s.ui().page.asked, 2);
    s.swipe((150.0, 50.0), (150.0, 290.0));
    s.wait(1.0);
    // What is over it, unseen, takes no clicks.
    s.click_at(150.0, 10.0);
    assert_eq!((s.ui().page.asked, s.ui().page.clicks), (2, 1));
    // Around a <scroll> as well.
    s.swipe((460.0, 250.0), (460.0, 100.0));
    s.wait(1.0);
    s.swipe((460.0, 50.0), (460.0, 80.0));
    assert_eq!(s.ui().page.around, 0);
    s.wait(1.0);
    s.swipe((460.0, 20.0), (460.0, 295.0));
    s.wait(1.0);
    s.swipe((460.0, 50.0), (460.0, 200.0));
    assert_eq!(s.ui().page.around, 1);
    s.check();
}

#[test]
fn pull_to_refresh_by_keyboard_and_reader() {
    let mut s = pull_to_refresh::screen();
    assert!(s.read_out().contains("button \"Refresh\""));
    s.reader_press("Refresh");
    assert_eq!(s.ui().page.asked, 1);
    s.ui_mut().page.loading = false;
    s.update();
    s.press(NamedKey::Tab);
    s.wait(1.0);
    let mut all = s.drawn().iter();
    let y = all.find(|b| b.bg_color_start == [0.0, 0.0, 1.0, 1.0]);
    assert!(y.unwrap().rect[1] > 0.0, "it shows with the keyboard on it");
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.asked, 2);
    s.ui_mut().page.loading = false;
    s.ui_mut().page.off = true;
    s.update();
    s.swipe((150.0, 50.0), (150.0, 200.0));
    assert_eq!(s.ui().page.asked, 2);
    assert_eq!(
        s.read_out().matches("Refresh").count(),
        1,
        "that of the other"
    );
}
