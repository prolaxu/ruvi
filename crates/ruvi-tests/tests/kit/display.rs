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
    assert_eq!(label(&s, "R").color, avatar::colors::DARK);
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
    assert_eq!(
        ["Rust", "Hot", "Picked"].map(|t| icons(&s, t).len()),
        [1, 1, 0]
    );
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
    assert_eq!(s.texts(), ["Ctrl", "A", "B"]);
    assert!(
        near(label(&s, "A").y, label(&s, "B").y),
        "side by side in a row"
    );
    assert_eq!(around(&s, "Ctrl").extra[0], 1.0, "a key has an edge");
}

#[test]
fn stat() {
    let s = stat::screen();
    let orders = ["Orders", "1,284", "12 more than last week"];
    assert_eq!(s.texts(), [&["Load", "42"][..], &orders].concat());
    assert!(label(&s, orders[2]).y > label(&s, orders[1]).y, "caption");
    assert_eq!(label(&s, "42").color, stat::colors::POSITIVE);
}

#[test]
fn empty_state() {
    let s = empty_state::screen();
    let texts = s.texts();
    assert_eq!(texts[..3], ["No notes", "Write one", "Nothing"]);
    assert_eq!(texts[4..], ["No mail", "Get some"], "an icon before it");
    assert!(label(&s, "Get some").y > label(&s, "No mail").y);
    let middle = label(&s, "No mail").x + "No mail".len() as f32 * 4.0;
    assert!(near(middle, 500.0), "in the middle: {middle}");
}

#[test]
fn a_disabled_chip_stays() {
    let mut s = chip::screen();
    let [x, y, w, h] = around(&s, "Off").rect;
    s.click_at(x + w - 20.0, y + h / 2.0);
    assert!(!s.ui().page.off);
}

/// The icons in the box around `text`, from left to right.
fn icons<V: View>(s: &Screen<V>, text: &str) -> Vec<TextLabel> {
    let b = around(s, text).bounds();
    let all = s.ui().texts().iter();
    all.filter(|t| t.weight == 0 && b.contains(t.x + 1.0, t.y + 1.0))
        .cloned()
        .collect()
}

#[test]
fn avatar_sizes_and_pictures() {
    let mut s = avatar::screen();
    let wide = |id: &str| (by_id(&s, id)[0].rect[2], by_id(&s, id)[0].rect[3]);
    assert_eq!((wide("tiny"), wide("huge")), ((24.0, 24.0), (80.0, 80.0)));
    assert_eq!((label(&s, "TT").size, label(&s, "BB").size), (10.0, 30.0));
    let [host, picture, ..] = by_id(&s, "own") else {
        panic!("an avatar and what is in it")
    };
    assert_eq!(host.rect, picture.rect, "what is inside fills it");
    assert!(picture.style[0] >= 20.0, "and is as round");
    assert!(!s.shows("Z"), "instead of initials");
    assert_eq!(wide("nobody"), (40.0, 40.0), "without a name");
    let out = s.read_out();
    assert!(out.contains("image \"Ada Lovelace\""), "{out}");
    assert!(out.contains("image \"Zoe\""), "{out}");
}

#[test]
fn badge_props() {
    let mut s = badge::screen();
    assert_eq!(label(&s, "Dark").color, badge::colors::WARNING);
    let (host, count) = (by_id(&s, "host")[0], by_id(&s, "count")[0]);
    let right = |b: BoxInstance| b.rect[0] + b.rect[2];
    assert_eq!(count.bg_color_start, badge::colors::NEGATIVE, "filled");
    assert!(right(count) > right(host) && count.rect[1] < host.rect[1]);
    assert!(count.rect[0] < right(host), "over its corner");
    let drawn = |text| {
        let at = around(&s, text).rect;
        let mut all = s.drawn().iter();
        let b = all.rfind(|b| b.rect == at);
        b.expect("drawn").bg_color_start[3]
    };
    assert!(drawn("Faint") < drawn("Dark"), "transparent");
    assert!(s.shows("Inside"));

    s.resize(320.0, 800.0);
    s.check();
    let (cut, long) = (by_id(&s, "cut")[0].rect, by_id(&s, "long")[0].rect);
    assert!(cut[2] <= 320.0 && cut[3] < 24.0, "one line: {cut:?}");
    assert!(long[2] <= 320.0 && long[3] > 30.0, "more lines: {long:?}");
}

#[test]
fn chip_props() {
    let mut s = chip::screen();
    let green = around(&s, "Green");
    assert_eq!(green.border_color, chip::colors::POSITIVE);
    assert_eq!(label(&s, "Green").color, chip::colors::POSITIVE);
    assert_eq!(around(&s, "Line").border_color, chip::colors::LINE);
    assert_eq!(label(&s, "Yellow").color, chip::colors::WARNING);
    assert!(icons(&s, "Yellow")[0].x > label(&s, "Yellow").x);
    assert!(around(&s, "Square").style[0] < 8.0);
    let high = |text: &str| around(&s, text).rect[3];
    assert_eq!((high("Extra"), high("Small")), (48.0, 20.0));
    assert_eq!(high("Gone"), 24.0, "its button doesn't make it higher");
    assert!(s.shows("Inside"));

    let before = icons(&s, "Liked")[0].text.clone();
    s.click("Filter");
    let after = icons(&s, "Liked");
    assert_eq!(after.len(), 1, "one icon instead of the other");
    assert_ne!(after[0].text, before);

    let normal = icons(&s, "Rust")[0].text.clone();
    assert_ne!(icons(&s, "Gone")[0].text, normal, "icon-remove");
    s.reader_press("Throw away");
    assert_eq!(s.ui().page.removed, 10);
}

#[test]
fn a_long_chip_keeps_its_button_in_a_narrow_window() {
    let mut s = chip::screen();
    s.resize(320.0, 800.0);
    s.check();
    let [x, _, w, h] = by_id(&s, "cut")[0].rect;
    assert!(x + w <= 320.0 && h == 32.0, "{x} {w} {h}");
    s.reader_press(
        "Remove A chip with a text that is longer than the window is wide, so it ends in dots",
    );
    assert_eq!(s.ui().page.removed, 100);
}

#[test]
fn chips_of_a_list() {
    let mut s = chip::screen();
    s.ui_mut().page.tags = ["ann", "bob", "cy"]
        .map(|n| chip::Tag { name: n.into() })
        .into();
    s.update();
    s.reader_press("Remove bob");
    assert!(s.shows("ann") && !s.shows("bob") && s.shows("cy"));
}

#[test]
fn a_chip_with_a_model_takes_itself_away() {
    let mut s = chip::screen();
    let out = s.read_out();
    assert!(out.contains("button \"Remove Mine\""), "{out}");
    s.reader_press("Remove Mine");
    assert!(!s.ui().page.there && !s.shows("Mine"));
    // The others are the page's to take away.
    s.reader_press("Remove Rust");
    assert!(s.shows("Rust"));
    s.ui_mut().page.there = true;
    s.update();
    assert!(s.shows("Mine"));
    s.click("Filter");
    let out = s.read_out();
    assert!(out.contains("button \"Filter\", selected"), "{out}");
}
