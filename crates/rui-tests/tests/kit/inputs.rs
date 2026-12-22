use super::*;
use rui::NamedKey;

page!(input, "input");
page!(textarea, "textarea");
page!(field, "field");
page!(checkbox, "checkbox");
page!(toggle, "toggle");
page!(radio, "radio");
page!(number_input, "number-input");
page!(search, "search");
page!(rating, "rating");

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
    assert_eq!(s.texts(), ["Sync"], "no check mark");
    s.click("Sync");
    assert!(s.ui().page.on);
    assert_eq!(s.texts().len(), 2, "a check mark");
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
    let clear = s.texts().last().map(|t| t.to_string());
    s.click(&clear.expect("the clear button"));
    assert_eq!(s.ui().page.query, "");
    assert!(s.shows("Find"), "{:?}", s.texts());
}

#[test]
fn rating() {
    let mut s = rating::screen();
    let star = s.texts()[0].to_string();
    assert_eq!(s.count(&star), 10, "two of five");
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
