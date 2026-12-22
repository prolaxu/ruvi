use super::*;

page!(avatar, "avatar");
page!(badge, "badge");
page!(chip, "chip");
page!(kbd, "kbd");
page!(stat, "stat");
page!(empty_state, "empty-state");

#[test]
fn avatar() {
    let s = avatar::screen();
    assert!(s.shows("AL") && s.shows("+3"), "{:?}", s.texts());
    assert!(!s.shows("N"), "an icon instead of initials");
    let (ada, more) = (by_id(&s, "ada")[0], by_id(&s, "more")[0]);
    assert_eq!((ada.rect[2], more.rect[2]), (40.0, 56.0), "size");
    assert!(more.style[0] < ada.style[0], "square");
    assert_eq!(by_id(&s, "red")[0].bg_color_start, avatar::colors::NEGATIVE);
    assert_eq!(label(&s, "R").color, avatar::colors::WARNING);
}

#[test]
fn badge() {
    let s = badge::screen();
    assert_eq!(label(&s, "New").color, badge::colors::POSITIVE);
    assert!(around(&s, "New").bg_color_start[3] > 0.0);
    let outline = around(&s, "Beta");
    assert_eq!((outline.bg_color_start, outline.extra[0]), (CLEAR, 1.0));
}

#[test]
fn chip() {
    let mut s = chip::screen();
    s.click("Rust");
    assert_eq!((s.ui().page.clicked, s.ui().page.removed), (1, 0));
    // The close button is at its end.
    let [x, y, w, h] = by_id(&s, "tag")[0].rect;
    s.click_at(x + w - 18.0, y + h / 2.0);
    assert_eq!(
        (s.ui().page.clicked, s.ui().page.removed),
        (1, 1),
        "@remove only"
    );
    assert_eq!(around(&s, "Picked").bg_color_start, chip::colors::PRIMARY);
    assert_eq!(around(&s, "Hot").bg_color_start, chip::colors::NEGATIVE);
    assert_eq!(s.ui().texts().iter().filter(|t| t.weight == 0).count(), 3);
    let (line, tight) = (around(&s, "Line"), around(&s, "Tight"));
    assert_eq!((line.bg_color_start, line.extra[0]), (CLEAR, 1.0));
    assert_eq!((line.rect[3], tight.rect[3]), (32.0, 24.0), "dense");

    s.click("Filter");
    assert_eq!(around(&s, "Filter").bg_color_start, chip::colors::PRIMARY);
    s.click("Filter");
    assert_eq!(around(&s, "Filter").bg_color_start, chip::colors::SURFACE_2);
}

#[test]
fn chip_clickable() {
    let s = chip::screen();
    let has_hover = |text: &str| {
        let rect = around(&s, text).rect;
        let meta = s.ui().meta();
        let mut hosts = meta.interactive.iter();
        hosts.any(|it| s.ui().boxes()[it.index].rect == rect && it.press_scale < 1.0)
    };
    assert!(has_hover("Line") && !has_hover("Still"));
}

#[test]
fn kbd() {
    let s = kbd::screen();
    assert_eq!(s.texts(), ["Ctrl"]);
    assert_eq!(around(&s, "Ctrl").extra[0], 1.0, "a key has an edge");
}

#[test]
fn stat() {
    let s = stat::screen();
    assert_eq!(s.texts(), ["Load", "42"]);
    assert_eq!(label(&s, "42").color, stat::colors::POSITIVE);
}

#[test]
fn empty_state() {
    let s = empty_state::screen();
    assert_eq!(s.texts(), ["No notes", "Write one", "Nothing"]);
}

#[test]
fn a_disabled_chip_stays() {
    let mut s = chip::screen();
    let [x, y, w, h] = around(&s, "Off").rect;
    s.click_at(x + w - 20.0, y + h / 2.0);
    assert!(!s.ui().page.off);
}
