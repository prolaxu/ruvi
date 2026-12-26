use super::*;
use ruvi::NamedKey;

page!(dialog, "dialog");
page!(drawer, "drawer");
page!(menu, "menu");
page!(menu_item, "menu-item");
page!(submenu, "submenu");
page!(btn_dropdown, "btn-dropdown");
page!(select, "select");
page!(select_option, "select-option");
page!(notify, "notify");
page!(confirm, "confirm");
page!(tooltip, "tooltip");
page!(popover, "popover");
page!(context_menu, "context-menu");
page!(autocomplete, "autocomplete");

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
    assert_eq!(s.texts().len(), 5, "an icon too: {:?}", s.texts());
    assert_eq!(label(&s, "Delete").color, menu_item::colors::NEGATIVE);
    s.click("Rename");
    assert_eq!(s.ui().page.renamed, 1);
}

#[test]
fn an_item_with_a_menu() {
    let mut s = menu_item::screen();
    s.ui_mut().page.more = true;
    s.update();
    s.click("More");
    s.click("First");
    assert_eq!(s.ui().page.renamed, 1);
    assert!(s.shows("Second"), "auto-close");
    let list = around(&s, "First").rect;
    assert!(list[1] > 0.0 && s.place_of("Second").is_none_or(|r| r.h < 30.0));
}

#[test]
fn submenu() {
    let mut s = submenu::screen();
    s.click("More");
    s.click("Pick");
    assert!(!s.shows("Pick"));
    s.click("Stay");
    s.click("Again");
    s.click("Again");
    assert_eq!(s.ui().page.picked, 3);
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
    assert_eq!(label(&s, "Red").color, btn_dropdown::colors::DARK);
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
fn a_select_shows_a_list() {
    let mut s = select::screen();
    s.click("City");
    assert!(s.shows("Rome") && s.shows("No. 3"), "with captions");
    s.click("Oslo");
    assert_eq!(s.ui().page.city, "", "disabled");
    s.click("Lima");
    assert_eq!((s.ui().page.city.as_str(), s.ui().page.changed), ("3", 1));
    assert!(
        s.shows("Lima") && !s.shows("3") && !s.shows("Rome"),
        "its text: {:?}",
        s.texts()
    );
    s.ui_mut().page.city = "7".into();
    s.update();
    assert!(s.shows("7"), "one that isn't in the list");
    s.ui_mut().page.city.clear();
    s.update();

    assert!(s.shows("None yet"));
    s.click("Seen");
    s.click("Rome");
    s.click("Lima");
    assert!(
        s.ui().page.cities[0].seen && s.ui().page.cities[2].seen,
        "it stays open"
    );
    assert!(
        s.shows("Rome, Lima") && !s.shows("None yet"),
        "{:?}",
        s.texts()
    );
    assert_eq!(s.ui().page.changed, 3);
    s.press(NamedKey::Escape);
    s.reader_press("Clear");
    assert_eq!(s.ui().page.cleared, 1);
}

#[test]
fn an_autocomplete_shows_a_list() {
    let mut s = autocomplete::screen();
    s.click("Listed");
    s.type_text("b");
    assert!(s.shows("None of them"), "it knows that there is nothing");
    let city = |name: &str| autocomplete::City {
        name: name.into(),
        shut: name == "Berlin",
    };
    s.ui_mut().page.matches = vec![city("Berlin"), city("Bern")];
    s.update();
    assert!(!s.shows("None of them") && s.shows("Berlin"));
    s.press(NamedKey::ArrowDown);
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.place, "Bern", "Berlin is off");
}

#[test]
fn select_option() {
    let mut s = select_option::screen();
    s.click("Small");
    assert_eq!(s.ui().page.size, "s");
    assert_eq!(label(&s, "Small").color, select_option::colors::PRIMARY);
    assert_eq!(s.texts().len(), 4, "one check mark");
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
    s.ui_mut().page.saved = true;
    s.update();
    s.point_at(10.0, 400.0);
    s.wait(4.0);
    assert!(s.ui().page.saved);
    s.wait(2.0);
    assert!(!s.ui().page.saved, "it closes by itself");
    s.wait(1000.0);
    assert!(s.ui().page.lost, "not with timeout 0");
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

#[test]
fn popover() {
    let mut s = popover::screen();
    s.click("Filter");
    let panel = around(&s, "Inside");
    assert!(label(&s, "Inside").y > label(&s, "Filter").y);
    s.click("Inside");
    assert_eq!((s.ui().page.hits, s.ui().page.open), (1, true));
    assert!(near(panel.rect[2], 200.0 - 32.0), "width: {:?}", panel.rect);
    s.click_at(900.0, 700.0);
    assert!(!s.ui().page.open);
    s.click("Above");
    assert!(label(&s, "Over it").y < label(&s, "Above").y);
    s.press(NamedKey::Escape);
    assert!(!s.ui().page.over);
}

#[test]
fn context_menu() {
    let mut s = context_menu::screen();
    s.right_click("File");
    assert!(s.shows("Copy"));
    s.click("Copy");
    assert_eq!((s.ui().page.copied, s.ui().page.menu), (1, false));
    s.right_click("File");
    s.press(NamedKey::ArrowDown);
    s.press(NamedKey::ArrowDown);
    s.press(NamedKey::Enter);
    assert_eq!((s.ui().page.cut, s.ui().page.menu), (1, false));
}

#[test]
fn autocomplete() {
    let mut s = autocomplete::screen();
    s.click("Where to");
    s.type_text("ber");
    assert!(s.shows("Berlin") && s.shows("Bern") && !s.shows("Oslo"));
    s.type_text("l");
    assert!(!s.shows("Bern"), "it goes on typing with the list open");
    s.press(NamedKey::Backspace);
    s.press(NamedKey::ArrowDown);
    s.press(NamedKey::ArrowDown);
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.city, "Bern");
    assert!(!s.shows("Berlin"), "closed");
    s.type_text("x");
    assert_eq!(s.ui().page.city, "Bernx", "and it has the keyboard again");
    let boxes = s.ui().boxes().iter().filter(|b| b.rect[2] > 0.0);
    assert!(boxes.count() < 12, "no list when nothing matches");
    s.click("Off");
    s.type_text("a");
    assert_eq!(s.ui().page.off, "");
}

#[test]
fn select_with_the_keyboard() {
    let mut s = select::screen();
    s.press(NamedKey::Tab);
    s.press(NamedKey::ArrowDown);
    s.press(NamedKey::ArrowDown);
    s.press(NamedKey::ArrowDown);
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.size, "l");
    s.press(NamedKey::ArrowDown);
    assert!(s.shows("Small"), "the focus is back on the field");
}

#[test]
fn disabled_overlays_stay_shut() {
    let mut s = select::screen();
    s.click("Off");
    assert!(!s.shows("Opened"));
    let mut s = btn_dropdown::screen();
    s.click("Off");
    assert!(!s.shows("Opened"));
    let mut s = menu_item::screen();
    s.click("Off");
    assert_eq!(s.ui().page.renamed, 0);
    let mut s = select_option::screen();
    s.click("Off");
    assert_eq!(s.ui().page.size, "");
}

#[test]
fn ways_out_of_a_dialog() {
    let mut s = dialog::screen();
    s.ui_mut().page.no_esc = true;
    s.update();
    s.press(NamedKey::Escape);
    assert!(s.ui().page.no_esc);
    s.click_at(5.0, 5.0);
    assert!(!s.ui().page.no_esc);

    s.ui_mut().page.no_out = true;
    s.update();
    s.click_at(5.0, 5.0);
    assert!(s.ui().page.no_out);
    s.press(NamedKey::Escape);
    assert!(!s.ui().page.no_out);

    // Persistent for as long as something is going on.
    (s.ui_mut().page.maybe, s.ui_mut().page.busy) = (true, true);
    s.update();
    s.press(NamedKey::Escape);
    s.click_at(5.0, 5.0);
    assert!(s.ui().page.maybe);
    s.ui_mut().page.busy = false;
    s.update();
    s.press(NamedKey::Escape);
    assert!(!s.ui().page.maybe);

    s.ui_mut().page.auto = true;
    s.update();
    s.click("Any");
    assert_eq!((s.ui().page.auto, s.ui().page.under), (false, 10));
}

#[test]
fn how_big_a_dialog_is() {
    for (w, h) in [(320.0, 600.0), (1280.0, 800.0)] {
        let mut s = dialog::screen();
        s.resize(w, h);
        s.ui_mut().page.full = true;
        s.update();
        let full = |b: &BoxInstance| b.rect == [0.0, 0.0, w, h] && b.bg_color_start[3] == 1.0;
        assert!(s.ui().boxes().iter().any(full), "maximized");
        s.click("Shut");
        assert!(!s.ui().page.full);
        s.ui_mut().page.wide = true;
        s.update();
        assert!(near(around(&s, "Wide").rect[2], w - 32.0), "full-width");
        s.press(NamedKey::Escape);
        s.ui_mut().page.tall = true;
        s.update();
        // As drawn: scrolling doesn't change the layout.
        let top = |s: &ruvi::testing::Screen<dialog::UiState>| {
            let all = s.labels().iter();
            all.clone().find(|t| t.text == "Tall").expect("it shows").y
        };
        assert!(top(&s) > 0.0 && top(&s) < 60.0, "the top is in sight");
        s.point_at(w / 2.0, h / 2.0);
        s.wheel(400.0);
        s.settle();
        assert!(top(&s) < -200.0, "it scrolls: {}", top(&s));
        s.press(NamedKey::Escape);

        // Beside it, the page can be used.
        s.ui_mut().page.beside = true;
        s.update();
        assert!(label(&s, "Beside").y > h - 80.0);
        let [x, y, ..] = by_id(&s, "behind")[0].rect;
        s.click_at(x + 5.0, y + 5.0);
        assert_eq!((s.ui().page.under, s.ui().page.beside), (1, true));
        s.check();
    }
}

#[test]
fn a_drawer_on_a_phone() {
    let mut s = drawer::screen();
    s.resize(320.0, 600.0);
    s.ui_mut().page.left = true;
    s.update();
    let w = around(&s, "Menu").rect[2];
    assert_eq!(w, 272.0, "some of the page is left");
    s.click_at(310.0, 300.0);
    assert!(!s.ui().page.left);
    s.ui_mut().page.stuck = true;
    s.update();
    s.click_at(310.0, 300.0);
    s.press(NamedKey::Escape);
    assert!(s.ui().page.stuck);
    assert_eq!(around(&s, "Stuck").extra[0], 0.0, "not bordered");
}

#[test]
fn a_menu_that_stays_open() {
    let mut s = menu::screen();
    s.ui_mut().page.more = true;
    s.update();
    s.click("Wide");
    s.click("Stay");
    s.press(NamedKey::Escape);
    s.click_at(900.0, 700.0);
    assert_eq!((s.ui().page.picked, s.ui().page.wide), (10, true));
    let host = by_id(&s, "host")[0].rect;
    let list = |b: &&BoxInstance| b.rect[3] == 100.0;
    let list = s.ui().boxes().iter().find(list).expect("max-height").rect;
    assert_eq!((list[0], list[2]), (host[0], host[2]), "fit");
    assert!(near(list[1], host[1] + host[3] + 10.0), "offset");
}

#[test]
fn an_active_menu_item() {
    let mut s = menu_item::screen();
    s.ui_mut().page.more = true;
    s.update();
    assert_eq!(label(&s, "On").color, menu_item::colors::PRIMARY);
    assert!(label(&s, "Ctrl+S").x > 800.0, "at the end");
    s.check();
}

#[test]
fn a_context_menu_that_stays_open() {
    let mut s = context_menu::screen();
    s.right_click("Long");
    s.click("Stay");
    assert_eq!((s.ui().page.cut, s.ui().page.long), (10, true));
    assert!(s.ui().boxes().iter().any(|b| b.rect[3] == 120.0));
    s.press(NamedKey::Escape);
    s.click_at(990.0, 790.0);
    assert!(s.ui().page.long, "persistent");
}

#[test]
fn a_persistent_popover() {
    let mut s = popover::screen();
    s.click("Stuck");
    s.press(NamedKey::Escape);
    s.click_at(900.0, 700.0);
    assert!(s.ui().page.stuck);
    let host = by_id(&s, "host")[0].rect;
    let list = |b: &&BoxInstance| b.rect[3] == 100.0;
    let list = s.ui().boxes().iter().find(list).expect("max-height").rect;
    assert!(list[2] >= 280.0 && near(list[0] + list[2], host[0] + host[2]));
}

#[test]
fn a_tooltip_at_its_anchor() {
    let mut s = tooltip::screen();
    s.ui_mut().page.more = true;
    s.update();
    s.hover("Below");
    let (host, tip) = (by_id(&s, "below")[0].rect, around(&s, "Down there").rect);
    assert!(tip[1] > host[1] + host[3], "below");
    assert!(
        near(tip[0] + tip[2], host[0] + host[2]),
        "in line at the right"
    );
    s.hover("Beside");
    let (host, tip) = (by_id(&s, "beside")[0].rect, around(&s, "Over there").rect);
    assert!(tip[0] > host[0] + host[2]);
    s.point_at(990.0, 790.0);
    s.hover("Slow");
    assert!(!s.shows("At last"));
    s.wait(0.5);
    assert!(s.shows("At last"));
    s.point_at(990.0, 790.0);
    assert!(s.shows("At last"));
    s.wait(0.3);
    assert!(!s.shows("At last"));
}

#[test]
fn where_a_tooltip_goes() {
    let mut s = tooltip::screen();
    s.ui_mut().page.more = true;
    s.update();
    s.hover("Side");
    let host = by_id(&s, "host")[0].rect;
    let tip = around(&s, "Rich");
    assert!(
        near(tip.rect[0], host[0] + host[2] + 10.0),
        "{:?}",
        tip.rect
    );
    assert_eq!(tip.bg_color_start, tooltip::colors::NEGATIVE);
    let mut s = tooltip::screen();
    s.ui_mut().page.more = true;
    s.update();
    s.hover("Mid");
    let (mid, tip) = (by_id(&s, "mid")[0].rect, around(&s, "Middle").rect);
    assert!(
        near(mid[0] + 80.0, tip[0] + tip[2] / 2.0),
        "{mid:?} {tip:?}"
    );
    let mut s = tooltip::screen();
    s.ui_mut().page.more = true;
    s.update();
    s.hover("Long");
    let long = s.texts().into_iter().find(|t| t.starts_with("So much"));
    let tip = around(&s, long.expect("it shows"));
    assert!(tip.rect[2] <= 100.0 && tip.rect[3] > 40.0, "{:?}", tip.rect);
}

#[test]
fn no_is_an_answer_too() {
    let mut s = confirm::screen();
    s.ui_mut().page.stuck = true;
    s.update();
    s.press(NamedKey::Escape);
    s.click_at(5.0, 5.0);
    assert!(s.ui().page.stuck);
    s.click("No");
    assert_eq!((s.ui().page.stuck, s.ui().page.kept), (false, 1));

    s.ui_mut().page.told = true;
    s.update();
    assert!(!s.shows("Cancel"));
    s.type_text("Ann");
    s.ui_mut().page.name.clear();
    s.update();
    s.click("OK");
    assert!(s.ui().page.told, "not without a name");
    s.click("Name");
    s.type_text("Ann");
    s.click("OK");
    assert_eq!(
        (s.ui().page.told, s.ui().page.name.as_str()),
        (false, "Ann")
    );
    s.ui_mut().page.told = true;
    s.resize(320.0, 600.0);
    s.check();
}

#[test]
fn a_message_with_an_action() {
    let mut s = notify::screen();
    s.ui_mut().page.gone = true;
    s.ui_mut().page.busy = true;
    s.update();
    let [x, y, _, h] = around(&s, "Deleted").rect;
    assert!(x < 60.0 && y + h > 700.0, "bottom left");
    s.click("Undo");
    assert_eq!((s.ui().page.gone, s.ui().page.undone), (false, 1));
    s.wait(100.0);
    assert!(s.ui().page.busy);

    // It waits while the pointer is on it.
    s.ui_mut().page.gone = true;
    s.update();
    s.hover("Deleted");
    s.wait(20.0);
    assert!(s.ui().page.gone);
    s.point_at(500.0, 400.0);
    s.wait(3.0);
    s.wait(3.0);
    assert!(!s.ui().page.gone);

    // And while the keyboard is on its button.
    let mut s = notify::screen();
    s.ui_mut().page.gone = true;
    s.update();
    for _ in 0..3 {
        s.press(NamedKey::Tab);
    }
    s.wait(20.0);
    assert!(s.ui().page.gone);
    s.press(NamedKey::Enter);
    assert_eq!((s.ui().page.gone, s.ui().page.undone), (false, 1));
}

#[test]
fn a_message_on_a_phone() {
    let mut s = notify::screen();
    s.resize(320.0, 600.0);
    s.ui_mut().page.saved = true;
    s.ui_mut().page.busy = true;
    s.update();
    for text in ["Saved", "Working"] {
        let [x, _, w, _] = around(&s, text).rect;
        assert!(x >= 0.0 && x + w <= 320.0, "{x} {w}");
    }
    assert!(label(&s, "Working").y > label(&s, "Saved").y + 30.0, "both");
    s.check();
}

#[test]
fn an_option_of_several() {
    let mut s = select_option::screen();
    s.ui_mut().page.more = true;
    s.update();
    s.click("Red");
    assert!(s.ui().page.red);
    assert_eq!(label(&s, "Red").color, select_option::colors::PRIMARY);
    s.click("Red");
    assert!(!s.ui().page.red);
    assert!(s.shows("Warm"));
}

fn selects() -> ruvi::testing::Screen<select::UiState> {
    let mut s = select::screen();
    s.ui_mut().page.more = true;
    s.update();
    s
}

#[test]
fn a_select_says_what_is_wrong() {
    let mut s = selects();
    assert!(s.shows("Nothing") && s.shows("One of two"));
    s.ui_mut().page.bad = true;
    s.update();
    assert!(s.shows("Not that") && !s.shows("One of two"));
    let read = s.read_out();
    assert!(read.contains("Not that"), "{read}");
    s.click("Nothing");
    s.type_text("n12");
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.pick, "n12");
    assert!(!s.shows("n13"));
    s.press(NamedKey::ArrowUp);
    assert!(s.shows("n13"), "Up opens it too");
    s.press(NamedKey::Escape);
    s.reader_press("Clear");
    assert_eq!((s.ui().page.pick.as_str(), s.ui().page.cleared), ("", 1));
    assert!(!s.shows("n13"), "and it stays shut");
    s.check();
}

#[test]
fn a_select_of_several() {
    let mut s = selects();
    s.click("Several");
    s.click("Red");
    s.click("Blue");
    assert_eq!((s.ui().page.red, s.ui().page.blue), (true, true));
    s.press(NamedKey::Escape);
    assert!(!s.shows("Blue") && s.shows("Red"));
    s.click("Fixed");
    assert!(!s.shows("Opened"), "readonly");
}

#[test]
fn a_select_in_a_small_window() {
    let mut s = selects();
    s.resize(320.0, 300.0);
    s.click("Bare");
    let at = s.place_of("Bare list").expect("it shows");
    assert!(
        at.y > 0.0 && at.y < 300.0 && at.x < 320.0,
        "{} {}",
        at.x,
        at.y
    );
    s.press(NamedKey::Escape);
    s.check();
}

#[test]
fn autocomplete_with_nothing_to_suggest() {
    let mut s = autocomplete::screen();
    s.ui_mut().page.more = true;
    s.update();
    s.click("Other");
    s.type_text("a");
    assert!(s.shows("Aa") && !s.shows("Nothing found"));
    s.type_text("b");
    assert!(!s.shows("Aa") && s.shows("Nothing found"));
    s.press(NamedKey::Backspace);
    s.press(NamedKey::Escape);
    assert!(!s.shows("Aa"));
    let alt = ruvi::ModifiersState::ALT;
    s.press_with(alt, ruvi::Key::Named(NamedKey::ArrowDown));
    assert!(s.shows("Aa"), "Alt+Down opens it");
    s.press(NamedKey::ArrowDown);
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.other, "Aa");
    s.reader_press("Clear");
    assert_eq!((s.ui().page.other.as_str(), s.ui().page.cleared), ("", 1));
    s.ui_mut().page.bad = true;
    s.update();
    assert!(s.shows("No such place"));
    s.click("Fixed");
    s.type_text("z");
    assert_eq!(s.ui().page.fixed, "", "readonly");
    s.resize(320.0, 600.0);
    s.check();
}

#[test]
fn a_split_button() {
    let mut s = btn_dropdown::screen();
    s.ui_mut().page.more = true;
    s.update();
    s.click("Send");
    assert_eq!(s.ui().page.sent, 1);
    assert!(!s.shows("Later"));
    let send = around(&s, "Send").rect;
    s.click_at(send[0] + send[2] + 15.0, send[1] + send[3] / 2.0);
    s.click("Later");
    s.press(NamedKey::Escape);
    assert_eq!(s.ui().page.sent, 11);
    assert!(s.shows("Later"), "it stays open");

    let mut s = btn_dropdown::screen();
    s.ui_mut().page.more = true;
    s.update();
    s.click("Busy");
    s.click("No main");
    assert!(!s.shows("Opened"));
    assert_eq!(s.ui().page.sent, 0);
    let no = around(&s, "No arrow").rect;
    s.click_at(no[0] + no[2] + 15.0, no[1] + no[3] / 2.0);
    assert!(!s.shows("N"));
    s.click("Over");
    assert!(label(&s, "Over it").y < label(&s, "Over").y, "above");
    s.press(NamedKey::Escape);
    s.check();
}
