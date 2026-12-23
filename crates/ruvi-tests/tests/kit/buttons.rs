use super::*;

page!(btn, "btn");
page!(btn_group, "btn-group");
page!(btn_toggle, "btn-toggle");
page!(btn_option, "btn-option");
page!(fab, "fab");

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
