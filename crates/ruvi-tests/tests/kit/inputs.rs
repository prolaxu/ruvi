use super::*;
use ruvi::NamedKey;

page!(color_picker, "color-picker");
page!(input, "input");
page!(textarea, "textarea");
page!(field, "field");
page!(checkbox, "checkbox");
page!(toggle, "toggle");
page!(radio, "radio");
page!(number_input, "number-input");
page!(search, "search");
page!(rating, "rating");
page!(date, "date");
page!(time, "time");

#[test]
fn input() {
    let mut s = input::screen();
    assert!(s.shows("Name") && s.shows("Ada"), "label and placeholder");
    s.click("Name");
    s.type_text("Grace Hopper");
    assert_eq!(s.ui().page.name, "Grace Ho", "maxlength falls through");
    assert!(!s.shows("Ada"));
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.sent, 1);

    s.click("Password");
    s.type_text("abc");
    assert_eq!(s.ui().page.secret, "abc");
    assert!(!s.shows("abc") && s.shows("•••"), "{:?}", s.texts());

    let height = |s: &Screen<input::UiState>, id: &str| by_id(s, id)[0].rect[3];
    assert_eq!(height(&s, "dense"), 42.0);
    assert_eq!(height(&s, "bound"), 42.0, "no label yet");
    s.ui_mut().page.what = "Zip".into();
    s.update();
    assert!(s.shows("Zip"));
    assert_eq!(height(&s, "bound"), 52.0, "room for the label");
}

#[test]
fn textarea() {
    let mut s = textarea::screen();
    let empty = by_id(&s, "area")[0].rect[3];
    assert!(empty > 80.0, "four lines tall: {empty}");
    let (name, hint) = (label(&s, "Message"), label(&s, "Say hi"));
    let gap = hint.y - (name.y + name.size * 1.3);
    assert!(gap < 6.0, "the placeholder is on the first line: {gap}");
    s.click("Say hi");
    for _ in 0..6 {
        s.type_text("x");
        s.press(NamedKey::Enter);
    }
    assert_eq!(s.ui().page.body, "x\nx\nx\nx\nx\nx\n");
    assert!(
        by_id(&s, "area")[0].rect[3] > empty,
        "it grows with its text"
    );
}

#[test]
fn field() {
    let mut s = field::screen();
    assert_eq!(s.texts(), ["Email", "control", "Work address"]);
    s.ui_mut().page.bad = true;
    s.update();
    assert_eq!(s.texts(), ["Email", "control", "Not an email"]);
    s.ui_mut().page.bad = false;
    s.ui_mut().page.silent = true;
    s.update();
    assert_eq!(
        s.texts()[3..],
        ["Code", "control", "Six digits"],
        "no message: the hint"
    );
}

#[test]
fn checkbox() {
    let mut s = checkbox::screen();
    assert_eq!(s.texts(), ["Sync", "Off"], "no check mark");
    s.click("Sync");
    assert!(s.ui().page.on);
    assert_eq!(s.texts().len(), 3, "a check mark");
    let filled = checkbox::colors::PRIMARY;
    let mut boxes = s.ui().boxes().iter();
    let tick = boxes.find(|b| b.bg_color_start == filled).expect("filled");
    assert_eq!(tick.border_color, filled, "to its edge");
    s.click("Sync");
    assert!(!s.ui().page.on);

    s.ui_mut().page.more = true;
    s.update();
    let tall = |s: &Screen<checkbox::UiState>, t: &str| around(s, t).rect[3];
    assert!(tall(&s, "Red") < tall(&s, "Sync"), "dense");
    s.click("Red");
    let mut boxes = s.ui().boxes().iter();
    assert!(boxes.any(|b| b.bg_color_start == checkbox::colors::NEGATIVE));
}

#[test]
fn toggle() {
    let mut s = toggle::screen();
    let on = |s: &Screen<toggle::UiState>| {
        let primary = toggle::colors::PRIMARY;
        s.ui().boxes().iter().any(|b| b.bg_color_start == primary)
    };
    assert!(!on(&s));
    s.click("Dark mode");
    assert!(s.ui().page.on && on(&s), "on, in its color");
    s.click("Dark mode");
    assert!(!s.ui().page.on && !on(&s));
    s.click("Alarm");
    let mut boxes = s.ui().boxes().iter();
    assert!(boxes.any(|b| b.bg_color_start == toggle::colors::NEGATIVE));
}

#[test]
fn radio() {
    let mut s = radio::screen();
    s.click("Large");
    assert_eq!(s.ui().page.size, "l");
    s.click("Small");
    assert_eq!(s.ui().page.size, "s", "one of the set");
    let dot = |s: &Screen<radio::UiState>| {
        let (ring, dot) = (by_id(s, "red")[1], by_id(s, "red")[2]);
        assert_eq!(ring.border_color, radio::colors::NEGATIVE);
        (dot.rect[2], dot.bg_color_start)
    };
    assert_eq!(dot(&s).0, 0.0, "empty");
    s.click("Red");
    assert_eq!(dot(&s), (8.0, radio::colors::NEGATIVE));
}

#[test]
fn number_input() {
    let mut s = number_input::screen();
    assert!(s.shows("Quantity") && s.shows("0"));
    for want in [1, 2, 3, 3] {
        s.click("+");
        assert_eq!(s.ui().page.qty, want, "up to max");
    }
    for want in [2, 1, 1] {
        s.click("−");
        assert_eq!(s.ui().page.qty, want, "down to min");
    }
    for tenths in 1..=12 {
        s.click_nth("+", 1);
        let want = format!("{}", tenths as f32 / 10.0);
        assert!(s.shows(&want), "{want} in {:?}", s.texts());
    }
}

#[test]
fn search() {
    let mut s = search::screen();
    s.click("Find");
    s.type_text("milk");
    assert_eq!(s.ui().page.query, "milk");
    assert!(!s.shows("Find"));
    let [x, y, w, h] = around(&s, "milk").rect;
    s.click_at(x + w + 20.0, y + h / 2.0);
    assert_eq!(s.ui().page.query, "");
    assert!(s.shows("Find"), "{:?}", s.texts());
}

#[test]
fn rating() {
    let mut s = rating::screen();
    let star = s.texts()[0].to_string();
    assert_eq!(s.count(&star), 15, "three of five");
    s.click_nth(&star, 3);
    assert_eq!(s.ui().page.stars, 4);
    let lit = s.ui().texts().iter();
    let lit = lit.filter(|t| t.color == rating::colors::WARNING).count();
    assert_eq!(lit, 4);
    s.click_nth(&star, 0);
    assert_eq!(s.ui().page.stars, 1);
    s.click_nth(&star, 0);
    assert_eq!(s.ui().page.stars, 0, "clicking the last lit one clears it");
    s.click_nth(&star, 6);
    assert_eq!((s.ui().page.stars, s.ui().page.hearts), (0, 2));
    let red = s.ui().texts().iter();
    let red = red.filter(|t| t.color == rating::colors::NEGATIVE).count();
    assert_eq!(red, 2, "color");
}

#[test]
fn date() {
    let mut s = date::screen();
    s.click("2024-02-29");
    assert!(s.shows("February 2024"));
    // From Monday 29 January to Sunday 3 March.
    assert_eq!((s.count("29"), s.count("3"), s.count("31")), (2, 2, 1));
    let day = |s: &Screen<date::UiState>, d: &str| label(s, d).clone();
    let (monday, thursday) = (label(&s, "Mo").x, label(&s, "Th").x);
    assert!(
        (day(&s, "5").x - monday).abs() < 10.0,
        "the 5th is a Monday"
    );
    assert!((day(&s, "8").x - thursday).abs() < 10.0);
    assert_eq!(around(&s, "8").bg_color_start, CLEAR);
    assert_eq!(day(&s, "31").color, date::colors::FAINT, "of January");
    s.press(NamedKey::Tab);
    s.press(NamedKey::PageDown);
    assert!(s.shows("March 2024"));
    s.press(NamedKey::PageUp);
    s.press(NamedKey::PageUp);
    s.press(NamedKey::PageUp);
    assert!(s.shows("December 2023"), "over the new year");
    s.click("25");
    assert_eq!(s.ui().page.leaves, "2023-12-25");
    assert!(!s.shows("December 2023"), "closed");
    s.click("2023-12-25");
    let red = date::colors::NEGATIVE;
    assert_eq!(around(&s, "25").bg_color_start, red, "the one picked");
    s.press(NamedKey::Escape);

    // An empty one opens at this month, and takes no nonsense.
    for text in ["", "soon", "2024-13-40"] {
        s.ui_mut().page.any = text.into();
        s.update();
        s.click(if text.is_empty() { "YYYY-MM-DD" } else { text });
        assert!(s.shows("Mo") && s.shows("15"), "{text}");
        s.press(NamedKey::Escape);
    }
    s.click("Off");
    assert!(!s.shows("Mo"));
}

/// Every day for 400 years is the one after the day before, in the right
/// weekday column.
#[test]
fn dates_are_right() {
    let mut cal = date::RuviDate {
        from: "1899-12-01".into(),
        ..Default::default()
    };
    cal.show();
    let mut last = String::new();
    for _ in 0..400 * 12 {
        cal.forward();
        let days = cal.weeks.iter().flat_map(|w| &w.days);
        let inside: Vec<_> = days.filter(|d| d.inside).collect();
        let (y, m) = (cal.year, cal.month);
        let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
        let long = match m {
            2 => 28 + usize::from(leap),
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        };
        assert_eq!(inside.len(), long, "{y}-{m}");
        assert_eq!(inside[0].text, format!("{y:04}-{m:02}-01"));
        assert!(inside[0].text > last);
        last = inside[long - 1].text.clone();
    }
    cal.from = "2026-12-22".into();
    cal.show();
    let tuesday = &cal.weeks[3].days[1];
    assert_eq!(tuesday.text, "2026-12-22");
}

#[test]
fn time() {
    let mut s = time::screen();
    s.click("14:30");
    assert!(s.shows("14") && s.shows("30"));
    s.click("+");
    s.click_nth("+", 1);
    s.click("Set");
    assert_eq!(s.ui().page.at, "15:45");
    s.ui_mut().page.at = "9:5 pm".into();
    s.update();
    s.click("9:5 pm");
    s.click("Set");
    assert_eq!(s.ui().page.at, "09:00", "what it can't read is 0");
    s.click("Off");
    assert!(!s.shows("Set"));
}

/// `disable`: dimmed, and neither clicks, keys nor typing do anything.
#[test]
fn disabled_inputs() {
    macro_rules! off {
        ($($page:ident: $empty:expr,)*) => {$(
            let mut s = $page::screen();
            s.click("Off");
            s.type_text("a");
            s.press(NamedKey::ArrowUp);
            s.press(NamedKey::ArrowRight);
            assert_eq!(s.ui().page.off, $empty, stringify!($page));
            assert!(s.drawn().iter().any(|b| b.extra[2] == 0.5), "dimmed");
        )*};
    }
    off! {
        checkbox: false,
        toggle: false,
        radio: "",
        input: "",
        textarea: "",
        search: "",
    }
    let mut s = number_input::screen();
    let plus = s.count("+");
    s.click_nth("+", plus - 1);
    s.press(NamedKey::ArrowUp);
    assert_eq!(s.ui().page.off, 0.0);
    let mut s = rating::screen();
    let [x, y, w, h] = by_id(&s, "off")[0].rect;
    s.click_at(x + w / 2.0, y + h / 2.0);
    assert_eq!(s.ui().page.off, 0.0);
}

#[test]
fn color_picker() {
    let hex = |s: &Screen<color_picker::UiState>| ruvi::color::to_hex(s.ui().page.tint);
    let mut s = color_picker::screen();
    s.click("Tint");
    s.click("Set");
    assert_eq!(hex(&s), "#1e90ff", "opening and closing changes nothing");
    s.click("Tint");
    s.click("Hex");
    s.type_text("#22c55e");
    assert_eq!(hex(&s), "#1e90ff", "not until Set");
    s.click("Set");
    assert_eq!(hex(&s), "#22c55e");
    assert!(s.shows("#22c55e") && !s.shows("Set"));
    s.click("Tint");
    s.ui_mut().color_picker_1.brightness = 0.0;
    s.update();
    s.click("Set");
    assert_eq!(hex(&s), "#000000", "the sliders");
    s.click("Off");
    assert!(!s.shows("Set"));
}
