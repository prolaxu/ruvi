use super::*;

page!(btn, "btn");
page!(btn_group, "btn-group");
page!(btn_toggle, "btn-toggle");
page!(btn_option, "btn-option");
page!(fab, "fab");
page!(fab_action, "fab-action");

#[test]
fn btn() {
    let mut s = btn::screen();
    s.click("Save");
    assert_eq!(s.ui().page.saved, 1);
    s.click(&ruvi_icon(&s, 1));
    assert_eq!(s.ui().page.saved, 11, "an icon button");

    let (save, flat, big) = (around(&s, "Save"), around(&s, "Flat"), around(&s, "Big"));
    assert_eq!(save.bg_color_start, btn::colors::PRIMARY);
    assert_eq!(big.bg_color_start, btn::colors::POSITIVE);
    assert_eq!(flat.bg_color_start, CLEAR, "flat has no fill");
    assert_eq!((save.rect[3], big.rect[3]), (40.0, 48.0), "size");
    s.click("Busy");
    assert_eq!(s.ui().page.saved, 11, "busy: no clicks");
    s.click("Send");
    assert_eq!(s.ui().page.saved, 1011);
    s.click("Send");
    s.press(ruvi::NamedKey::Enter);
    assert_eq!(s.ui().page.saved, 1011, "sent once");
}

#[test]
fn btn_with_a_link() {
    let mut s = btn::screen();
    s.click("Website");
    assert_eq!(s.ui().page.saved, 1);
    assert_eq!(s.opened_url().as_deref(), Some("https://ruvi.example"));
    let out = s.read_out();
    assert!(
        out.contains("link \"Website\"") && out.contains("button \"Save\""),
        "{out}"
    );
}

#[test]
fn btn_to_a_page() {
    let mut s = btn::screen();
    s.click("Help");
    assert_eq!((s.ui().page.saved, &*s.ui().route.path), (1, "/help"));
    assert!(s.read_out().contains("link \"Help\""));
}

#[test]
fn btn_looks() {
    let mut s = btn::screen();
    let (next, line) = (around(&s, "Next"), around(&s, "Line"));
    assert_eq!(label(&s, "Next").color, btn::colors::DARK);
    let after = s
        .ui()
        .texts()
        .iter()
        .find(|t| t.x > label(&s, "Next").x && t.weight == 0);
    assert!(
        after.is_some_and(|t| next.bounds().contains(t.x, t.y)),
        "icon-right"
    );
    assert_eq!(
        (line.bg_color_start, line.extra[0]),
        (CLEAR, 1.0),
        "outline"
    );
    assert_eq!(line.border_color, btn::colors::NEGATIVE);
    assert_eq!(label(&s, "Line").color, btn::colors::NEGATIVE);
    assert!(around(&s, "Pill").style[0] > around(&s, "Save").style[0]);
    assert_eq!(around(&s, "Tight").rect[3], 32.0, "dense");
    let lift = |text: &str| {
        let i = s.ui().boxes().iter().position(|b| *b == around(&s, text));
        let mut all = s.ui().meta().interactive.iter();
        all.find(|it| Some(it.index) == i).map(|it| it.hover_lift)
    };
    assert_eq!(
        (lift("Save"), lift("Next")),
        (Some(1.0), Some(0.0)),
        "unelevated"
    );

    // Bound to state: the border, the corners, the text and the icon.
    let icon = |s: &Screen<btn::UiState>| {
        let x = label(s, "Hot").x;
        let mut all = s.ui().texts().iter();
        let i = all.find(|t| t.weight == 0 && t.y > label(s, "Hot").y - 5.0 && t.x < x);
        i.expect("an icon").text.to_string()
    };
    let (cold, close) = (around(&s, "Hot"), icon(&s));
    assert_eq!(cold.border_color, btn::colors::POSITIVE);
    s.ui_mut().page.hot = true;
    s.update();
    let hot = around(&s, "Hot");
    assert_eq!(hot.border_color, btn::colors::NEGATIVE);
    assert_eq!(label(&s, "Hot").color, btn::colors::NEGATIVE);
    assert!(hot.style[0] > cold.style[0] && icon(&s) != close);
}

/// The `n`th text shown: an icon's character.
fn ruvi_icon<V: View>(s: &Screen<V>, n: usize) -> String {
    s.texts()[n].to_string()
}

#[test]
fn btn_group() {
    let mut s = btn_group::screen();
    let (a, b) = (around(&s, "A").rect, around(&s, "B").rect);
    assert!(
        near(a[0] + a[2] + 1.0, b[0]) && a[1] == b[1],
        "side by side"
    );
    assert_eq!(
        (around(&s, "A").style[0], around(&s, "B").style[0]),
        (0.0, 0.0)
    );
    let drawn = s.drawn().iter();
    let clipped = drawn.filter(|b| b.clip[2] > 0.0 && b.extra[1] == 10.0);
    assert!(clipped.count() >= 2, "round only at the ends of the group");
    s.click("B");
    assert_eq!(s.ui().page.picked, "b");
}

#[test]
fn btn_toggle() {
    let mut s = btn_toggle::screen();
    s.click("Grid");
    assert_eq!(s.ui().page.view, "grid");
    s.click("List");
    assert_eq!(s.ui().page.view, "list");
}

#[test]
fn btn_option() {
    let mut s = btn_option::screen();
    assert_eq!(around(&s, "Grid").bg_color_start, CLEAR);
    s.click("Grid");
    assert_eq!(s.ui().page.view, "grid");
    let primary = btn_option::colors::PRIMARY;
    assert_eq!(around(&s, "Grid").bg_color_start, primary, "picked");
    s.hover("Grid");
    s.wait(1.0);
    assert_eq!(under(&s, "Grid"), primary, "under the pointer too");
    assert_eq!(around(&s, "List").bg_color_start, CLEAR);
    s.click("Map");
    assert_eq!(
        around(&s, "Map").bg_color_start,
        btn_option::colors::NEGATIVE
    );
    assert_eq!(label(&s, "Map").color, btn_option::colors::WARNING);
}

#[test]
fn fab() {
    let mut s = fab::screen();
    let help = label(&s, "Help");
    assert!(help.x > 800.0 && help.y < 100.0, "its position");
    assert_eq!(help.color, fab::colors::TEXT);
    assert_eq!(around(&s, "Help").bg_color_start, fab::colors::NEGATIVE);
    s.click("Help");
    s.click_at(950.0, 750.0);
    s.click("Page");
    let page = &s.ui().page;
    assert_eq!((page.asked, page.added, page.under), (1, 1, 1));
}

#[test]
fn disabled_buttons() {
    let mut s = btn::screen();
    s.click("Off");
    s.press(ruvi::NamedKey::Enter);
    assert!(!s.ui().page.off);
    let mut s = btn_option::screen();
    s.click("Off");
    assert_eq!(s.ui().page.off, "");
}

#[test]
fn btn_sizes_and_shapes() {
    let s = btn::screen();
    let high = |text: &str| around(&s, text).rect[3];
    assert_eq!((high("Tiny"), high("Huge")), (24.0, 56.0));
    let round = |id: &str| (by_id(&s, id)[0].rect[2], by_id(&s, id)[0].rect[3]);
    assert_eq!(round("tiny"), (24.0, 24.0));
    assert_eq!(round("huge"), (56.0, 56.0));
    assert_eq!(around(&s, "Sharp").style[0], 0.0, "square");
    assert_eq!(high("Tall"), 80.0, "stretch");

    let (over, icon) = (label(&s, "Over"), icon_in(&s, "Over"));
    assert!(icon.y + icon.size <= over.y, "stack: the icon is above");
}

/// The icon in the box around `text`.
fn icon_in<V: View>(s: &Screen<V>, text: &str) -> ruvi::TextLabel {
    let b = around(s, text).bounds();
    let mut all = s.ui().texts().iter();
    let icon = all.find(|t| t.weight == 0 && b.contains(t.x + 1.0, t.y + 1.0));
    icon.unwrap_or_else(|| panic!("no icon by {text:?}"))
        .clone()
}

#[test]
fn btn_align() {
    let s = btn::screen();
    let left = |text: &str| label(&s, text).x - around(&s, text).rect[0];
    assert_eq!(left("To the left"), 16.0);
    let wide = "To the right".len() as f32 * 7.0;
    assert_eq!(left("To the right") + wide, 300.0 - 16.0);
    let icon = icon_in(&s, "Apart").x - around(&s, "Apart").rect[0];
    assert_eq!(icon, 16.0, "between: the icon at one end");
    assert_eq!(left("Apart") + "Apart".len() as f32 * 7.0, 284.0);
}

#[test]
fn a_long_btn_stays_in_a_narrow_window() {
    let mut s = btn::screen();
    s.resize(320.0, 800.0);
    s.check();
    for (id, high) in [("cut", 40.0..41.0), ("long", 45.0..90.0)] {
        let [x, _, w, h] = by_id(&s, id)[0].rect;
        assert!(x >= 0.0 && x + w <= 320.0, "{id}: {x} {w}");
        assert!(high.contains(&h), "{id}: {h}");
    }
}

#[test]
fn btn_percentage() {
    let mut s = btn::screen();
    let bar = |s: &Screen<btn::UiState>| {
        let [host, bar, ..] = by_id(s, "half") else {
            panic!("a button and its bar")
        };
        (host.rect, bar.rect)
    };
    assert_eq!(bar(&s).1[2], 0.0, "not while it isn't loading");
    s.ui_mut().page.sending = true;
    for (done, part) in [(50.0, 0.5), (-3.0, 0.0), (400.0, 1.0), (f32::NAN, 0.0)] {
        s.ui_mut().page.done = done;
        s.update();
        let ([x, y, w, h], [bx, by, bw, bh]) = bar(&s);
        assert_eq!((x, y, h), (bx, by, bh), "{done}: it fills the button");
        assert!(near(bw, w * part), "{done}: {bw} of {w}");
        s.ui_mut().page.done = 0.0;
    }
}

#[test]
fn btn_slots() {
    let mut s = btn::screen();
    assert!(s.shows("Hold on") && s.shows("3 new"));
    let out = s.read_out();
    assert!(out.contains("button \"Mail\""), "{out}");
    assert!(out.contains("button \"Hold on Wait\", disabled"), "{out}");
}

#[test]
fn btn_keys() {
    let mut s = btn::screen();
    s.press(ruvi::NamedKey::Tab);
    s.press(ruvi::NamedKey::Enter);
    s.press(ruvi::NamedKey::Space);
    assert_eq!(s.ui().page.saved, 2);
    // All that can be used, and nothing that is loading or disabled.
    let mut seen = String::new();
    for _ in 0..60 {
        s.press(ruvi::NamedKey::Tab);
        let out = s.read_out();
        seen += out.lines().find(|l| l.contains(", focused")).unwrap_or("");
    }
    assert!(seen.contains("\"Send\""), "{seen}");
    assert!(!seen.contains("\"Off\"") && !seen.contains("\"Busy\""));
}

#[test]
fn btn_option_props() {
    let mut s = btn_option::screen();
    s.click("Day");
    assert_eq!(s.ui().page.view, "day");
    s.click("Day");
    assert_eq!(s.ui().page.view, "", "clearable");
    s.click("List");
    s.click("List");
    assert_eq!(s.ui().page.view, "list", "the others stay picked");

    s.click("Locked");
    s.press(ruvi::NamedKey::Enter);
    assert_eq!(s.ui().page.kept, "one", "readonly");
    let primary = btn_option::colors::PRIMARY;
    assert_eq!(around(&s, "Kept").bg_color_start, primary, "not faded");

    let high = |text: &str| around(&s, text).rect[3];
    assert_eq!(
        (high("List"), high("Extra"), high("Small"), high("Tight")),
        (32.0, 48.0, 24.0, 28.0)
    );
    let (up, icon) = (label(&s, "Up"), icon_in(&s, "Up"));
    assert!(icon.y + icon.size <= up.y, "stack");
    let out = s.read_out();
    assert!(out.contains("radiobutton \"Week\", not checked"), "{out}");
    assert!(out.contains("radiobutton \"List\", checked"), "{out}");
    assert!(
        out.contains("radiobutton \"Off\", not checked, disabled"),
        "{out}"
    );
}

#[test]
fn btn_width() {
    let s = btn::screen();
    let wide = |text: &str| around(&s, text).rect[2];
    assert_eq!(wide("Wide"), 1000.0, "spread");
    assert_eq!(wide("My size"), 240.0, "a class of the page's wins");
    let (left, next) = (around(&s, "Left").rect, around(&s, "Next to it").rect);
    assert_eq!(left[0] + left[2] - 1.0, next[0], "one edge between two");
}

#[test]
fn btn_group_props() {
    let mut s = btn_group::screen();
    let (c, d) = (around(&s, "C"), around(&s, "D"));
    let lines = by_id(&s, "lines")[0];
    use btn_group::colors::*;
    assert_eq!((c.border_color, d.border_color), (NEGATIVE, POSITIVE));
    assert_eq!((c.rect[3], c.bg_color_start), (48.0, CLEAR));
    assert_eq!(d.rect[3], 32.0, "its own size");
    assert_eq!(c.rect[0], lines.rect[0], "the first is not cut off");
    assert_eq!(c.rect[0] + c.rect[2] - 1.0, d.rect[0], "one line between");
    assert_eq!(d.rect[0] + d.rect[2], lines.rect[0] + lines.rect[2]);

    let (e, f) = (around(&s, "E").rect, around(&s, "A longer one").rect);
    assert_eq!((e[2], f[2]), (500.0, 500.0), "spread, in equal parts");
    assert_eq!(by_id(&s, "wide")[0].style[0], 0.0, "square");

    let (g, wide) = (around(&s, "G"), around(&s, "As wide as this"));
    assert_eq!((g.rect[0], g.rect[2]), (wide.rect[0], wide.rect[2]));
    assert_eq!(g.rect[1] + g.rect[3] + 1.0, wide.rect[1], "vertical");
    assert_eq!((g.rect[3], label(&s, "G").color), (32.0, TEXT), "dense");
    let (h, i) = (around(&s, "H").rect, around(&s, "I").rect);
    assert_eq!(h[1] + h[3] - 1.0, i[1], "one line between");

    s.click("J");
    assert_eq!(s.ui().page.picked, "", "all are disabled");
    s.click("K");
    assert_eq!(
        s.ui().page.picked,
        "k",
        "but for the one that says it isn't"
    );
}

#[test]
fn btn_toggle_with_a_list() {
    let mut s = btn_toggle::screen();
    s.click("MI");
    assert_eq!((s.ui().page.unit.as_str(), s.ui().page.changed), ("mi", 1));
    s.click("NM");
    assert_eq!(s.ui().page.unit, "mi", "disabled");
    s.click("MI");
    assert_eq!((s.ui().page.unit.as_str(), s.ui().page.changed), ("", 2));
    s.click("Uno");
    s.click("Due");
    assert_eq!(s.ui().page.other, "1", "fields by other names");
    s.ui_mut().page.units.truncate(1);
    s.update();
    assert!(s.shows("KM") && !s.shows("MI"));
}

#[test]
fn btn_toggle_props() {
    let mut s = btn_toggle::screen();
    let size = |s: &Screen<btn_toggle::UiState>| s.ui().page.size.clone();
    assert_eq!(around(&s, "S").bg_color_start, btn_toggle::colors::POSITIVE);
    assert_eq!(label(&s, "S").color, btn_toggle::colors::DARK);
    assert!(around(&s, "S").style[0] > 100.0, "rounded");
    s.click("S");
    assert_eq!(size(&s), "", "clearable");
    s.click("Extra large");
    assert_eq!(size(&s), "xl");
    let (l, xl) = (around(&s, "L").rect, around(&s, "Extra large").rect);
    assert!(near(l[2], xl[2]) && l[2] > 400.0, "spread");
    let wide = by_id(&s, "wide")[0];
    assert_eq!((wide.bg_color_start, wide.extra[0]), (CLEAR, 0.0), "flat");
    let (one, more) = (around(&s, "One").rect, around(&s, "One and a half").rect);
    assert!(one[2] == more[2] && one[1] + one[3] < more[1], "vertical");
    assert!(icon_in(&s, "One").y < label(&s, "One").y, "stack");
    s.click("One and a half");
    assert_eq!(size(&s), "2", "a value that looks like a number");
    let picked = around(&s, "One and a half").bg_color_start;
    assert_eq!(picked, btn_toggle::colors::PRIMARY);
    for off in ["Fixed", "Off"] {
        s.click(off);
        assert_eq!(s.ui().page.view, "", "{off}");
    }
}

#[test]
fn many_options_stay_in_a_narrow_window() {
    let mut s = btn_toggle::screen();
    s.resize(320.0, 800.0);
    s.check();
    let [x, _, w, _] = by_id(&s, "many")[0].rect;
    assert!(x >= 0.0 && x + w <= 320.0, "{x} {w}");
    s.click("Every year");
    assert_eq!(s.ui().page.view, "d");
}

#[test]
fn btn_toggle_keys() {
    let mut s = btn_toggle::screen();
    s.press(ruvi::NamedKey::Tab);
    s.press(ruvi::NamedKey::Tab);
    s.press(ruvi::NamedKey::Space);
    assert_eq!(s.ui().page.view, "grid");
    let out = s.read_out();
    assert!(out.starts_with("radiogroup\n  radiobutton \"List\", not checked\n  radiobutton \"Grid\", checked, focused"), "{out}");
}

#[test]
fn fab_opens_its_actions() {
    let mut s = fab::screen();
    let send = around(&s, "Send").rect;
    assert!(send[0] == 16.0 && send[1] > 600.0, "bottom-left: {send:?}");
    assert!((40.0..56.0).contains(&send[3]), "mini: {send:?}");
    let (text, icon) = (label(&s, "Send"), icon_in(&s, "Send"));
    assert!(text.y >= send[1] + 4.0 && icon.y + icon.size <= send[1] + send[3] - 4.0);
    assert!(
        icon_in(&s, "Send").y > label(&s, "Send").y,
        "the text on top"
    );
    assert!(!s.shows("To Ann"));
    let icon = icon_in(&s, "Send").text;
    s.click("Send");
    assert!(s.ui().page.open && s.shows("To Ann"));
    assert_ne!(icon_in(&s, "Send").text, icon, "active-icon");
    let bob = around(&s, "To Bob").rect;
    assert!(bob[1] + bob[3] < send[1], "over the button");
    s.click("To Bob");
    assert_eq!(s.ui().page.sent, "bob");
    assert!(!s.ui().page.open && !s.shows("To Ann"), "and closed again");

    s.click("Send");
    s.press(ruvi::NamedKey::Escape);
    assert!(!s.ui().page.open, "Esc");
    s.click("Send");
    s.click("Page");
    assert!(!s.ui().page.open, "a click beside it");
    assert_eq!(s.ui().page.under, 0, "which does only that");

    s.click("Off");
    assert_eq!(s.ui().page.off, 0);
    let out = s.read_out();
    assert!(out.contains("button \"Help\"\n"), "opens nothing: {out}");
    assert!(out.contains("button \"Send\", closed"), "{out}");
    assert!(out.contains("button \"Off\", disabled"), "{out}");
}

#[test]
fn fab_action() {
    let mut s = fab_action::screen();
    s.reader_press("New");
    let out = s.read_out();
    assert!(out.contains("menuitem \"Star\""), "{out}");
    assert!(out.contains("menuitem \"Off\", disabled"), "{out}");
    let mail = around(&s, "Mail");
    assert_eq!(mail.bg_color_start, fab_action::colors::POSITIVE);
    assert_eq!(label(&s, "Mail").color, fab_action::colors::DARK);
    assert!(icon_in(&s, "Mail").x < label(&s, "Mail").x);
    assert!(icon_in(&s, "Left").x > label(&s, "Left").x);
    assert!(around(&s, "Left").style[0] < mail.style[0], "square");
    let bare = by_id(&s, "bare")[0].rect;
    assert_eq!((bare[2], bare[3]), (40.0, 40.0));
    s.click("Off");
    assert_eq!(s.ui().page.did, "");
    s.press(ruvi::NamedKey::Tab);
    s.press(ruvi::NamedKey::Enter);
    assert!(!s.ui().page.did.is_empty(), "with the keyboard");
    s.reader_press("New");
    s.resize(320.0, 500.0);
    s.check();
}

#[test]
fn fab_direction_and_persistent() {
    let mut s = fab::screen();
    s.ui_mut().page.more = true;
    s.update();
    s.click("Beside");
    let (fab, two) = (around(&s, "Beside").rect, around(&s, "Two").rect);
    assert!(two[0] > fab[0] + fab[2], "right of it");
    assert!(near(two[1] + two[3] / 2.0, fab[1] + fab[3] / 2.0));
    s.press(ruvi::NamedKey::Escape);
    s.click("Page");
    assert!(s.ui().page.stays, "neither Esc nor a click beside it");
    s.click("Two");
    assert!(!s.ui().page.stays, "an action does");
}
