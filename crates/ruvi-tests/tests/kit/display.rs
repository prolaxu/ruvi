use super::*;

page!(avatar, "avatar");
page!(badge, "badge");
page!(chip, "chip");
page!(kbd, "kbd");
page!(stat, "stat");
page!(empty_state, "empty-state");
page!(carousel, "carousel");
page!(carousel_slide, "carousel-slide");
page!(chat_message, "chat-message");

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

fn carousel_page() -> Screen<carousel::UiState> {
    let mut s = carousel::screen();
    s.ui_mut().page.photos = ["one", "two", "three"]
        .map(|n| carousel::Photo {
            id: n.into(),
            file: String::new(),
        })
        .into();
    s.update();
    s
}

/// Lets a change of slides end.
fn slid(s: &mut Screen<carousel::UiState>) {
    for _ in 0..3 {
        s.wait(0.7);
    }
}

#[test]
fn a_carousel_goes_from_slide_to_slide() {
    let mut s = carousel_page();
    s.check();
    assert!(s.shows("The lake") && !s.shows("The hill") && s.shows("At 1/3"));
    let out = s.read_out();
    assert!(out.contains("group \"Places\""), "{out}");
    assert!(out.contains("Slide 1 of 3"), "{out}");
    // At the first one there is nothing before.
    let main = out.split("Onward").next().unwrap_or_default();
    assert!(!main.contains("Previous slide"), "{out}");
    s.click("Onward");
    assert_eq!(s.ui().page.slide, "hill");
    // On the way, both are there, the next one coming from the right.
    s.wait(0.02);
    assert!(s.shows("The lake") && s.shows("The hill"));
    slid(&mut s);
    assert!(!s.shows("The lake") && s.shows("The hill") && s.shows("At 2/3"));
    assert_eq!(s.ui().page.came, 1);
    s.click("Onward");
    slid(&mut s);
    s.click("Onward");
    slid(&mut s);
    assert_eq!(s.ui().page.slide, "town", "the last one stays");
    assert!(!s
        .read_out()
        .split("Onward")
        .next()
        .unwrap()
        .contains("Next slide"));
    s.click("Second");
    slid(&mut s);
    assert!(s.shows("The hill"));
    // From the page.
    s.ui_mut().page.slide = "lake".into();
    s.update();
    slid(&mut s);
    assert!(s.shows("The lake") && !s.shows("The hill"));
}

#[test]
fn slides_of_a_carousel_come_and_go() {
    let mut s = carousel_page();
    s.ui_mut().page.extra = true;
    s.update();
    assert!(s.shows("At 1/4"));
    s.ui_mut().page.slide = "extra".into();
    s.update();
    slid(&mut s);
    assert!(s.shows("The extra") && s.shows("At 3/4"));
    s.ui_mut().page.extra = false;
    s.update();
    slid(&mut s);
    assert!(s.shows("The town") && s.shows("At 3/3"), "{:?}", s.texts());
}

#[test]
fn a_carousel_by_finger_and_by_keyboard() {
    let mut s = carousel_page();
    s.swipe((500.0, 60.0), (300.0, 62.0));
    slid(&mut s);
    assert_eq!(s.ui().page.slide, "hill");
    s.swipe((300.0, 60.0), (500.0, 62.0));
    slid(&mut s);
    assert_eq!(s.ui().page.slide, "lake");
    s.press(ruvi::NamedKey::Tab);
    s.press(ruvi::NamedKey::ArrowRight);
    slid(&mut s);
    assert_eq!(s.ui().page.slide, "hill");
    s.press(ruvi::NamedKey::ArrowLeft);
    slid(&mut s);
    assert_eq!(s.ui().page.slide, "lake");
    // The other one isn't swipeable.
    s.swipe((300.0, 280.0), (300.0, 240.0));
    slid(&mut s);
    assert_eq!(s.ui().page.photo, "");
}

#[test]
fn a_carousel_that_goes_by_itself() {
    let mut s = carousel_page();
    s.ui_mut().page.seconds = 3.0;
    s.update();
    // Not for people who want less motion.
    s.wait(9.0);
    slid(&mut s);
    assert!(s.shows("Photo one"));
    s.with_motion();
    s.ui_mut().page.seconds = 3.1;
    s.update();
    s.wait(2.0);
    assert!(s.shows("Photo one"));
    s.wait(1.1);
    slid(&mut s);
    assert_eq!(s.ui().page.photo, "two");
    // Not while the pointer is in it.
    s.hover("Photo two");
    s.wait(10.0);
    slid(&mut s);
    assert_eq!(s.ui().page.photo, "two");
    s.leave();
    s.wait(3.1);
    slid(&mut s);
    assert_eq!(s.ui().page.photo, "three");
    s.ui_mut().page.seconds = 0.0;
    s.update();
    s.wait(9.0);
    assert_eq!(s.ui().page.photo, "three");
}

#[test]
fn carousels_without_a_model() {
    let mut s = carousel_page();
    assert!(s.shows("Free 1"));
    s.click("Loose");
    assert!(
        s.shows("Free 3") && !s.shows("Free 1"),
        "round, and at once"
    );
    assert!(s.shows("Auto a"));
    s.with_motion();
    s.wait(4.1);
    slid(&mut s);
    assert!(s.shows("Auto b") && !s.shows("Auto a"));
}

/// A slide goes by what is around it, and can be told all of that.
#[test]
fn a_slide_alone() {
    let mut s = carousel_slide::screen();
    s.check();
    assert!(s.shows("Going") && s.shows("Coming") && !s.shows("Away"));
    let left = |s: &Screen<carousel_slide::UiState>, id: &str| {
        let ids = s.ui().meta().box_ids.iter();
        let i = ids.clone().position(|b| *b == Some(id));
        s.drawn()[i.expect("its box")].rect[0]
    };
    // The one that goes is at its place, the other one still beside it.
    assert!(left(&s, "a") < 200.0 && left(&s, "b") > 300.0);
    s.ui_mut().page.beside = false;
    s.update();
    assert!(left(&s, "a") < 0.0 && left(&s, "b") < 200.0);
    s.ui_mut().page.back = true;
    s.update();
    assert!(left(&s, "a") > 300.0);
    assert!(s.read_out().contains("group \"Slide 2 of 4\""));
}

#[test]
fn the_dots_and_pictures_of_a_carousel() {
    let mut s = carousel_page();
    let out = s.read_out();
    assert!(out.contains("tab \"Slide 1 of 3\", selected"), "{out}");
    s.reader_press("Slide 3 of 3");
    slid(&mut s);
    let on = [s.ui().page.slide.as_str(), s.ui().page.photo.as_str()];
    assert!(on == ["town", ""] || on == ["", "three"], "{on:?}");
}

#[test]
fn chat_messages() {
    let mut s = chat_message::screen();
    let place = |s: &Screen<chat_message::UiState>, t: &str| s.place_of(t).expect(t);
    let (theirs, mine) = (place(&s, "Hello there"), place(&s, "Hi"));
    assert!(theirs.x < 100.0 && mine.x > 500.0, "{theirs:?} {mine:?}");
    assert_eq!(
        around(&s, "Hi").bg_color_start,
        chat_message::colors::PRIMARY
    );
    assert_eq!(label(&s, "Hi").color, chat_message::colors::ON_PRIMARY);
    assert_eq!(
        around(&s, "Hello there").bg_color_start,
        chat_message::colors::SURFACE_2
    );
    // In line with the one that has a picture.
    assert_eq!(place(&s, "And another").x, theirs.x);
    // The day is above, in the middle; the time below.
    let day = place(&s, "Sunday");
    assert!(
        day.y < theirs.y && day.x > 450.0 && day.x < 550.0,
        "{day:?}"
    );
    assert!(place(&s, "10:15").y > theirs.y);
    // A line, a bubble; the time in the last.
    let (one, two) = (place(&s, "First"), place(&s, "Second"));
    assert!(two.y > one.y + 30.0, "{one:?} {two:?}");
    assert!(s.count("10:20") == 1 && place(&s, "10:20").y > two.y);
    assert_eq!(around(&s, "Colored").bg_color_start, [1.0, 1.0, 0.0, 1.0]);
    assert!(s.shows("A slot") && s.shows("AL") && s.shows("Yesterday") && s.shows("seen"));
    let out = s.read_out();
    assert!(
        out.contains("group \"Ada\"") && out.contains("group \"You\""),
        "{out}"
    );
    // A long one keeps clear of the other side, also on a phone.
    s.resize(320.0, 900.0);
    s.check();
    let long = around(
        &s,
        "A long text that goes on over several lines, as what people write often does",
    )
    .rect;
    assert!(long[0] >= 40.0 && long[0] + long[2] <= 320.0, "{long:?}");
}
