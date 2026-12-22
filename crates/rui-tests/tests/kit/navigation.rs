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
