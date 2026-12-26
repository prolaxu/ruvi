use super::*;

page!(tabs, "tabs");
page!(tab, "tab");
page!(tab_panel, "tab-panel");
page!(breadcrumbs, "breadcrumbs");
page!(breadcrumb, "breadcrumb");
page!(pagination, "pagination");
page!(steps, "steps");
page!(step, "step");

#[test]
fn tabs() {
    let mut s = tabs::screen();
    let (mail, files) = (label(&s, "Mail"), label(&s, "Files"));
    assert!(mail.y == files.y && mail.x < files.x, "in a row");
    s.click("Files");
    assert_eq!(s.ui().page.tab, "files");
    let (mid, end) = (label(&s, "Mid").x, label(&s, "End").x);
    assert!((400.0..600.0).contains(&mid) && end > 900.0, "{mid} {end}");
}

#[test]
fn tab() {
    let mut s = tab::screen();
    s.click("Mail");
    assert_eq!(s.ui().page.tab, "mail");
    assert_eq!(label(&s, "Mail").color, tab::colors::PRIMARY, "open");
    assert_eq!(label(&s, "Files").color, tab::colors::MUTED);
    s.click("Spam");
    assert_eq!(label(&s, "Spam").color, tab::colors::NEGATIVE, "color");
}

#[test]
fn tab_panel() {
    let mut s = tab_panel::screen();
    assert!(s.texts().is_empty());
    s.ui_mut().page.tab = "files".into();
    s.update();
    assert_eq!(s.texts(), ["Folders"]);
}

#[test]
fn breadcrumbs() {
    let s = breadcrumbs::screen();
    assert_eq!(s.texts(), ["Home", "/", "Here"]);
}

#[test]
fn breadcrumb() {
    let mut s = breadcrumb::screen();
    assert_eq!(s.count("/"), 1, "none after the last");
    s.click("Home");
    assert_eq!(s.ui().page.went, 1);
    assert_eq!(label(&s, "Here").color, breadcrumb::colors::TEXT);
}

#[test]
fn pagination() {
    let mut s = pagination::screen();
    s.ui_mut().page.at = 2;
    s.update();
    assert!(s.shows("Page 2 of 3"), "{:?}", s.texts());
    let (back, next) = (s.texts()[1].to_string(), s.texts()[2].to_string());
    s.click(&next);
    s.click(&next);
    assert_eq!(s.ui().page.at, 3, "up to max");
    for _ in 0..4 {
        s.click(&back);
    }
    assert_eq!(s.ui().page.at, 1);
    // The list got shorter while on its last page.
    (s.ui_mut().page.at, s.ui_mut().page.pages) = (9, 3);
    s.update();
    assert!(s.shows("Page 3 of 3"), "{:?}", s.texts());
    s.click(&back);
    assert_eq!(s.ui().page.at, 2, "back from the one shown");
    s.ui_mut().page.pages = 0;
    s.update();
    assert!(s.shows("Page 0 of 0"), "{:?}", s.texts());
    s.click(&next);
    s.click(&back);
    assert_eq!(s.ui().page.at, 1);
}

#[test]
fn steps() {
    let mut s = steps::screen();
    assert_eq!(label(&s, "Details").y, label(&s, "Pay").y, "in a row");
    s.click("Pay");
    assert_eq!(s.ui().page.at, 2);
}

#[test]
fn step() {
    let mut s = step::screen();
    assert!(s.shows("1") && s.shows("2"));
    s.click("Pay");
    assert_eq!(s.ui().page.at, 2);
    assert!(
        !s.shows("1") && s.shows("2"),
        "a check mark on what is done"
    );
    let red = around(&s, "3");
    assert_eq!(red.border_color, step::colors::NEGATIVE, "color");
    assert_eq!(red.bg_color_start, CLEAR, "not there yet");
    s.click("Red");
    assert_eq!(around(&s, "3").bg_color_start, step::colors::NEGATIVE);
}

#[test]
fn a_disabled_tab_stays_shut() {
    let mut s = tab::screen();
    s.click("Off");
    assert_eq!(s.ui().page.off, "");
}

#[test]
fn tabs_in_narrow_windows() {
    let mut s = tabs::screen();
    s.ui_mut().page.more = true;
    s.update();
    // All as wide, and the line in its own color.
    let (one, two) = (label(&s, "One"), label(&s, "Twoooo"));
    assert!(one.x < 500.0 && two.x > 500.0, "{} {}", one.x, two.x);
    s.click("One");
    assert_eq!(label(&s, "One").color, tabs::colors::NEGATIVE);
    let line = [tabs::colors::POSITIVE; 1];
    assert!(s
        .ui()
        .boxes()
        .iter()
        .any(|b| line.contains(&b.bg_color_start)));
    let (up, down) = (label(&s, "Up"), label(&s, "Down"));
    assert!(near(up.x, down.x) && down.y > up.y + 20.0, "vertical");

    s.resize(320.0, 800.0);
    assert!(
        label(&s, "Wrap 11").y > label(&s, "Wrap 0").y + 40.0,
        "wraps"
    );
    // As drawn: scrolling doesn't change the layout.
    let side = |s: &ruvi::testing::Screen<tabs::UiState>| {
        let at = s.place_of("Side 0").expect("it shows");
        (at.x, at.y)
    };
    let (x, y) = side(&s);
    let last = label(&s, "Side 11");
    assert_eq!(label(&s, "Side 0").y, last.y, "stays on one line");
    assert!(last.x > 600.0, "each as wide as its label: {}", last.x);
    s.point_at(x + 5.0, y + 5.0);
    s.wheel_sideways(200.0);
    s.settle();
    assert!(
        side(&s).0 < x - 100.0,
        "and scrolls: {:?} from {x}",
        side(&s)
    );
    s.check();
    s.resize(1280.0, 800.0);
    s.check();
}

#[test]
fn what_is_on_a_tab() {
    let mut s = tab::screen();
    s.ui_mut().page.more = true;
    s.update();
    let above = label(&s, "Above").clone();
    let icon = |s: &ruvi::testing::Screen<tab::UiState>, y: f32| {
        let mut all = s.ui().texts().iter();
        all.any(|t| t.weight == 0 && (t.y - y).abs() < 6.0)
    };
    assert!(!icon(&s, above.y), "its icon is over the text");
    assert!(icon(&s, label(&s, "Beside").y), "inline-label");
    let dot = |b: &&BoxInstance| b.bg_color_start == tab::colors::POSITIVE;
    assert_eq!(s.ui().boxes().iter().filter(dot).count(), 1, "alert");
    s.click("Above");
    assert_eq!(s.ui().page.tab, "a");
    assert_eq!(label(&s, "Above").color, tab::colors::NEGATIVE);
    assert_eq!(s.ui().boxes().iter().filter(dot).count(), 2, "and its line");
    s.check();
}

#[test]
fn breadcrumbs_wrap() {
    let mut s = breadcrumbs::screen();
    s.ui_mut().page.more = true;
    s.resize(320.0, 800.0);
    assert!(label(&s, "A").x > 200.0, "to the right");
    assert_eq!(label(&s, ">").color, breadcrumbs::colors::NEGATIVE);
    assert_eq!(label(&s, "B").color, breadcrumbs::colors::POSITIVE);
    let last = label(&s, "Folder 11");
    assert!(last.y > label(&s, "Folder 0").y && last.x + 40.0 < 320.0);
    s.check();
}

#[test]
fn breadcrumb_props() {
    let mut s = breadcrumb::screen();
    s.ui_mut().page.more = true;
    s.update();
    s.click("Icon");
    s.click("Off");
    assert_eq!(s.ui().page.went, 1);
    assert_eq!(label(&s, "|").color, breadcrumb::colors::NEGATIVE);
    assert_eq!(label(&s, "Active").color, breadcrumb::colors::POSITIVE);
}

type Pages = ruvi::testing::Screen<pagination::UiState>;

/// The numbers in the row of `<pagination id="...">`, left to right.
fn numbers(s: &Pages, id: &str) -> Vec<String> {
    let area = by_id(s, id)[0].bounds();
    let all = s.ui().texts().iter();
    let mut all: Vec<_> = all
        .filter(|t| t.weight != 0 && area.contains(t.x + 1.0, t.y + 1.0))
        .collect();
    all.sort_by(|a, b| a.x.total_cmp(&b.x));
    all.iter().map(|t| t.text.to_string()).collect()
}

fn pages(at: i32, pages: i32) -> Pages {
    let mut s = pagination::screen();
    let p = &mut s.ui_mut().page;
    (p.more, p.at, p.pages) = (true, at, pages);
    s.update();
    s
}

#[test]
fn a_button_for_each_page() {
    let shown = |at, max| numbers(&pages(at, max), "numbers").join(" ");
    assert_eq!(shown(1, 20), "1 2 3 4 5 … 20");
    assert_eq!(shown(10, 20), "1 … 9 10 11 … 20");
    assert_eq!(shown(20, 20), "1 … 16 17 18 19 20");
    assert_eq!(shown(2, 3), "1 2 3");
    assert_eq!(shown(1, 7), "1 2 3 4 5 6 7");
    assert_eq!(shown(1, 1), "1");
    assert_eq!(shown(1, 0), "");
    assert_eq!(shown(99, 20), "1 … 16 17 18 19 20", "too far");
    assert_eq!(numbers(&pages(10, 20), "plain").join(" "), "8 9 10 11 12");

    // However few there are, one of them is of the page it is at.
    for at in 1..=20 {
        let s = pages(at, 20);
        for most in [1, 2, 3, 4, 5, 9, 13_usize] {
            let mut shown = numbers(&s, &format!("most{most}"));
            // Without the arrows.
            shown.retain(|t| !t.starts_with(|c: char| c >= '\u{f000}'));
            assert!(shown.contains(&at.to_string()), "{at} of {most}: {shown:?}");
            assert_eq!(shown.len(), (most | 1).min(11), "{shown:?}");
        }
    }

    let mut s = pages(10, 20);
    s.reader_press("First page");
    assert_eq!(s.ui().page.at, 1);
    s.reader_press("Last page");
    assert_eq!(s.ui().page.at, 20);
    let mut s = pages(10, 20);
    s.click("…");
    assert_eq!(s.ui().page.at, 8, "the nearest left out");
    s.click("9");
    assert_eq!(s.ui().page.at, 9);
    let on = around(&s, "9");
    assert_eq!(on.bg_color_start, pagination::colors::NEGATIVE);
    let read = s.read_out();
    assert!(read.contains("Page 9"), "{read}");
    s.resize(320.0, 800.0);
    s.check();
}

#[test]
fn a_page_is_typed() {
    let mut s = pages(3, 20);
    assert!(s.shows("3 / 20"));
    for (typed, at) in [("12", 12), ("99", 12), ("x", 12), ("0", 12), ("7", 7)] {
        let shown = format!("{} / 20", s.ui().page.at);
        s.click(&shown);
        s.type_text(typed);
        s.press(ruvi::NamedKey::Enter);
        s.press(ruvi::NamedKey::Escape);
        assert_eq!(s.ui().page.at, at, "{typed}");
    }
}

#[test]
fn a_disabled_pagination_stays() {
    let mut s = pages(3, 20);
    assert_eq!(numbers(&s, "off"), ["2", "3", "4"]);
    let [x, y, _, h] = by_id(&s, "off")[0].rect;
    for n in 0..5 {
        s.click_at(x + 20.0 + 40.0 * n as f32, y + h / 2.0);
    }
    assert_eq!(s.ui().page.off, 2);
}

#[test]
fn steps_above_each_other() {
    let mut s = steps::screen();
    (s.ui_mut().page.more, s.ui_mut().page.at) = (true, 1);
    s.update();
    assert!(label(&s, "Second").y > label(&s, "First").y);
    assert!(s.shows("What to do first") && !s.shows("And then"));
    s.click("Next");
    assert!(!s.shows("What to do first") && s.shows("And then"));
    s.click("Locked");
    assert_eq!(s.ui().page.at, 2, "header-nav");
    assert!(s.shows("Short"));
    s.check();
    s.resize(320.0, 800.0);
    assert!(s.place_of("Short").is_none(), "contracted");
    s.check();
}

#[test]
fn how_a_step_is_doing() {
    let mut s = step::screen();
    s.ui_mut().page.more = true;
    s.update();
    assert!(s.shows("Optional") && s.shows("A"));
    assert_eq!(label(&s, "Wrong").color, step::colors::NEGATIVE);
    s.click("Off");
    s.click("Fixed");
    assert_eq!(s.ui().page.at, 0);
    assert!(!s.shows("Inside"));
    s.click("Tall");
    assert_eq!(s.ui().page.at, 10);
    assert!(s.shows("Inside"));
}

#[test]
fn the_page_shown_can_be_read_under_the_pointer() {
    let mut s = pages(2, 20);
    let r = by_id(&s, "numbers")[0].bounds();
    let mut all = s.labels().iter();
    let two = all.find(|t| &*t.text == "2" && r.contains(t.x, t.y));
    let (x, y) = two.map(|t| (t.x + 1.0, t.y + 8.0)).expect("its button");
    s.point_at(x, y);
    s.wait(1.0);
    let mut all = s.drawn().iter().rev();
    let on = all.find(|b| b.bounds().contains(x, y) && b.bg_color_start[3] > 0.0);
    assert_eq!(on.unwrap().bg_color_start, pagination::colors::NEGATIVE);
}
