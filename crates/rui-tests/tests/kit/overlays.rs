use super::*;
use rui::NamedKey;

page!(dialog, "dialog");
page!(drawer, "drawer");
page!(menu, "menu");
page!(menu_item, "menu-item");
page!(btn_dropdown, "btn-dropdown");
page!(select, "select");
page!(select_option, "select-option");
page!(notify, "notify");
page!(confirm, "confirm");
page!(tooltip, "tooltip");

#[test]
fn dialog() {
    let mut s = dialog::screen();
    assert!(s.texts().is_empty());
    s.ui_mut().page.open = true;
    s.update();
    assert_eq!(s.texts(), ["Hello"]);
    s.press(NamedKey::Escape);
    assert!(!s.ui().page.open);

    s.ui_mut().page.stuck = true;
    s.update();
    s.press(NamedKey::Escape);
    s.click_at(5.0, 5.0);
    assert!(s.shows("Answer me"), "persistent");

    s.ui_mut().page.stuck = false;
    s.ui_mut().page.low = true;
    s.update();
    let [_, y, w, h] = around(&s, "Low").rect;
    assert_eq!((y + h, w), (784.0, 300.0), "position and width");
}

#[test]
fn drawer() {
    let mut s = drawer::screen();
    s.ui_mut().page.left = true;
    s.update();
    assert!(label(&s, "Menu").x < 100.0);
    assert_eq!(around(&s, "Menu").rect[3], 800.0, "full height");
    s.click_at(900.0, 400.0);
    assert!(!s.ui().page.left);

    s.ui_mut().page.right = true;
    s.update();
    let [x, _, w, _] = around(&s, "Details").rect;
    assert_eq!((x, w), (800.0, 200.0), "side and width");
}

#[test]
fn menu() {
    let mut s = menu::screen();
    s.click("File");
    assert!(
        label(&s, "Save").y > label(&s, "File").y,
        "under its parent"
    );
    s.click("Save");
    assert_eq!((s.ui().page.picked, s.ui().page.open), (1, false));
    s.click("File");
    s.click("Note");
    assert!(!s.ui().page.open, "any click inside closes it");
    s.click("Up");
    assert!(label(&s, "Over").y < label(&s, "Up").y, "above");
}

#[test]
fn menu_item() {
    let mut s = menu_item::screen();
    assert!(s.shows("F2"));
    assert_eq!(s.texts().len(), 4, "an icon too: {:?}", s.texts());
    assert_eq!(label(&s, "Delete").color, menu_item::colors::NEGATIVE);
    s.click("Rename");
    assert_eq!(s.ui().page.renamed, 1);
}

#[test]
fn btn_dropdown() {
    let mut s = btn_dropdown::screen();
    s.click("Export");
    assert!(s.shows("PDF") && !s.shows("CSV"), "each opens its own");
    s.click("PDF");
    assert_eq!(s.ui().page.exported, "pdf");
    assert!(!s.shows("PDF"));

    let (red, flat, line) = (around(&s, "Red"), around(&s, "Flat"), around(&s, "Line"));
    assert_eq!(red.bg_color_start, btn_dropdown::colors::NEGATIVE);
    assert_eq!(label(&s, "Red").color, btn_dropdown::colors::WARNING);
    assert_eq!((flat.bg_color_start, flat.extra[0]), (CLEAR, 0.0));
    assert_eq!((line.bg_color_start, line.extra[0]), (CLEAR, 1.0));
}

#[test]
fn select() {
    let mut s = select::screen();
    assert!(s.shows("Shown"), "display");
    s.click("Size");
    s.click("Large");
    assert_eq!(s.ui().page.size, "l");
    assert!(s.shows("l") && !s.shows("Small"), "{:?}", s.texts());
}

#[test]
fn select_option() {
    let mut s = select_option::screen();
    s.click("Small");
    assert_eq!(s.ui().page.size, "s");
    assert_eq!(label(&s, "Small").color, select_option::colors::PRIMARY);
    assert_eq!(s.texts().len(), 3, "one check mark");
}

#[test]
fn notify() {
    let mut s = notify::screen();
    s.ui_mut().page.saved = true;
    s.update();
    assert!(s.shows("Saved") && s.shows("Just now"));
    assert!(label(&s, "Saved").x > 600.0, "top right");
    s.click("Page");
    assert_eq!(s.ui().page.clicks, 1, "the page stays usable");
    s.click("Saved");
    assert_eq!(s.ui().page.under, 0, "but not through the toast");
    assert!(s.ui().page.saved, "which stays");
    let [x, y, w, h] = around(&s, "Saved").rect;
    s.click_at(x + w - 28.0, y + h / 2.0);
    assert!(!s.ui().page.saved, "its close button");

    s.ui_mut().page.lost = true;
    s.update();
    let [x, y, w, h] = around(&s, "Offline").rect;
    assert!(
        near(x + w / 2.0, 500.0) && near(y + h, 784.0),
        "at the bottom"
    );
    let icon = s.ui().texts().iter().find(|t| t.y > y && t.weight == 0);
    assert_eq!(icon.map(|t| t.color), Some(notify::colors::NEGATIVE));
}

#[test]
fn confirm() {
    let mut s = confirm::screen();
    for (button, deleted) in [("Keep", 0), ("Delete", 1)] {
        s.ui_mut().page.ask = true;
        s.update();
        assert!(s.shows("Delete note?") && s.shows("For good."));
        s.click(button);
        assert_eq!((s.ui().page.ask, s.ui().page.deleted), (false, deleted));
    }
}

#[test]
fn tooltip() {
    let mut s = tooltip::screen();
    assert_eq!(s.texts(), ["Save", "Open", "Close"]);
    s.hover("Save");
    assert!(s.shows("Ctrl+S"));
    s.point_at(900.0, 700.0);
    assert!(!s.shows("Ctrl+S"));
    s.hover("Open");
    assert!(label(&s, "Ctrl+O").y < label(&s, "Open").y, "above");
    s.hover("Close");
    assert!(label(&s, "Ctrl+W").y > label(&s, "Close").y, "above=false");
}
