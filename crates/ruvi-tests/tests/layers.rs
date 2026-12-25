//! What overlays hold and where they go.

use ruvi::testing::Screen;

mod ui {
    ruvi::include_ui!("layers");
}

fn screen(rows: usize) -> Screen<ui::UiState> {
    let mut ui = ui::UiState::new();
    ui.page.rows = (0..rows)
        .map(|i| ui::Row {
            name: format!("row {i}"),
        })
        .collect();
    Screen::with_size(ui, 400.0, 500.0)
}

#[test]
fn lists_in_a_menu() {
    let mut s = screen(3);
    s.click("Menu");
    for i in 0..3 {
        assert!(s.shows(&format!("row {i}")));
    }
    assert!(!s.shows("row 3"));
    s.click("row 1");
    assert_eq!(
        (s.ui().page.ran.as_str(), s.ui().page.menu),
        ("row 1", false)
    );
}

#[test]
fn a_dialog_taller_than_the_window_scrolls() {
    let mut s = screen(40);
    s.ui_mut().page.dialog = true;
    s.update();
    let first = s.place_of("dialog row 0").expect("shown").y;
    assert!((0.0..500.0).contains(&first));
    s.point_at(200.0, 250.0);
    s.wheel(100.0);
    (0..60).for_each(|_| s.tick());
    let now = s.place_of("dialog row 0").expect("shown").y;
    assert!((first - now - 100.0).abs() < 1.0, "{first} to {now}");
    s.click("Done");
    assert!(!s.ui().page.dialog, "its last button can be reached");
}

#[test]
fn a_dialog_that_fits_keeps_its_size() {
    let mut s = screen(2);
    s.ui_mut().page.dialog = true;
    s.update();
    let (a, b) = (s.place_of("Pick"), s.place_of("Done"));
    let (a, b) = (a.expect("top").y, b.expect("bottom").y);
    assert!(a > 100.0 && b < 400.0, "in the middle: {a} to {b}");
    s.point_at(200.0, 250.0);
    s.wheel(100.0);
    (0..60).for_each(|_| s.tick());
    assert_eq!(
        s.place_of("Pick").map(|p| p.y),
        Some(a),
        "nothing to scroll"
    );
}

#[test]
fn a_select_in_a_dialog_that_scrolled() {
    let mut s = screen(40);
    s.ui_mut().page.dialog = true;
    s.update();
    s.point_at(200.0, 250.0);
    s.wheel(20.0);
    (0..60).for_each(|_| s.tick());
    let field = s.place_of("Pick").expect("still shown");
    s.click("Pick");
    let option = s.place_of("row 0").expect("the list is open");
    assert!(option.y > field.y, "under its field");
    assert!(option.y < field.y + 100.0, "right under it");
    s.click("row 30");
    assert_eq!(s.ui().page.picked, "row 30", "scrolled to in the list");
    assert!(s.ui().page.dialog, "the dialog stays");
}

#[test]
fn a_drawer_scrolls() {
    let mut s = screen(40);
    s.ui_mut().page.drawer = true;
    s.update();
    assert!(s.shows("drawer row 39"));
    s.point_at(100.0, 250.0);
    s.wheel(5000.0);
    (0..120).for_each(|_| s.tick());
    let end = s.place_of("Drawer end").expect("shown");
    assert!(end.y + end.h <= 500.0, "{}", end.y);
}

#[test]
fn a_menu_opens_where_there_is_room() {
    let mut s = screen(8);
    s.click("Menu"); // scrolled just into view, near the bottom
    let (menu, item) = (s.place_of("Menu"), s.place_of("row 7"));
    let (menu, item) = (menu.expect("shown"), item.expect("shown"));
    assert!(item.y + item.h < menu.y, "above: {} and {}", item.y, menu.y);
    assert!(s.place_of("row 0").expect("shown").y > 0.0);
    // Under it when it fits there.
    s.press(ruvi::NamedKey::Escape);
    s.point_at(200.0, 250.0);
    s.wheel(5000.0);
    (0..120).for_each(|_| s.tick());
    s.ui_mut().page.rows.truncate(1);
    s.click("Menu");
    let (menu, item) = (s.place_of("Menu"), s.place_of("row 0"));
    assert!(item.expect("shown").y > menu.expect("shown").y);
}

#[test]
fn tooltips_stay_in_the_window() {
    let mut s = screen(1);
    s.hover("Hint");
    let (host, tip) = (s.place_of("Hint"), s.place_of("Top hint"));
    assert!(
        tip.expect("open").y > host.expect("shown").y,
        "no room above"
    );
    s.hover("Low hint");
    let (host, tip) = (s.place_of("Low hint"), s.place_of("Bottom hint"));
    let (host, tip) = (host.expect("shown"), tip.expect("open"));
    assert!(
        tip.y < host.y && host.y - tip.y < 50.0,
        "{} {}",
        tip.y,
        host.y
    );
}

#[test]
fn the_page_does_not_scroll_under_a_dialog() {
    let mut s = screen(1);
    s.ui_mut().page.dialog = true;
    s.update();
    let before = s.place_of("Hint").map(|p| p.y);
    s.point_at(10.0, 490.0);
    s.wheel(200.0);
    (0..60).for_each(|_| s.tick());
    assert_eq!(s.place_of("Hint").map(|p| p.y), before);
}

#[test]
fn holds_up_under_stress() {
    crate::stress::stress(|| screen(40), |_, _| {});
}
