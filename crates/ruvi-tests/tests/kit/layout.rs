use super::*;

page!(splitter, "splitter");
page!(page, "page");
page!(layout, "layout");
page!(toolbar, "toolbar");
page!(toolbar_title, "toolbar-title");
page!(space, "space");
page!(separator, "separator");
page!(heading, "heading");
page!(section, "section");

#[test]
fn page() {
    let s = page::screen();
    // 600 wide in the middle of 1000, with 28 of padding.
    assert!(
        near(label(&s, "Content").x, 228.0),
        "{}",
        label(&s, "Content").x
    );
    assert!(near(label(&s, "Edge").x, 200.0), "padding=false");
}

#[test]
fn layout() {
    let mut s = layout::screen();
    assert!(s.shows("Drawer"));
    let y = |s: &Screen<layout::UiState>, t: &str| label(s, t).y;
    assert!(y(&s, "Header") < y(&s, "Page") && y(&s, "Page") < y(&s, "Footer"));
    assert!(label(&s, "Page").x >= 300.0, "beside the drawer");
    s.resize(500.0, 800.0);
    assert!(
        !s.shows("Drawer") && s.shows("Page"),
        "no drawer on a narrow window"
    );
}

#[test]
fn only_the_page_of_a_layout_scrolls() {
    use ruvi::{Key, ModifiersState, NamedKey};
    let mut s = layout::screen();
    let footer = label(&s, "Footer").y;
    assert!(footer > 750.0, "at the bottom of the window: {footer}");
    s.ui_mut().page.tall = true;
    s.update();
    let y = |s: &Screen<layout::UiState>, t: &str| s.place_of(t).map(|r| r.y);
    let stays = ["Header", "Drawer", "Footer"].map(|t| y(&s, t));
    let end = y(&s, "End");
    s.press_with(ModifiersState::empty(), Key::Named(NamedKey::End));
    assert!(s.ui().page.tall && y(&s, "End") < end, "the End key");
    assert!(y(&s, "End").is_some_and(|y| y < footer), "all of it");
    assert_eq!(["Header", "Drawer", "Footer"].map(|t| y(&s, t)), stays);
    s.press(NamedKey::Home);
    s.point_at(600.0, 400.0);
    s.wheel(300.0);
    assert!(y(&s, "Page") < Some(0.0), "the wheel over the page");
    assert_eq!(["Header", "Drawer", "Footer"].map(|t| y(&s, t)), stays);
}

#[test]
fn toolbar() {
    let s = toolbar::screen();
    let (bar, dense) = (by_id(&s, "bar")[0], by_id(&s, "dense")[0]);
    assert_eq!((bar.rect[3], dense.rect[3]), (56.0, 44.0));
    assert_eq!(bar.bg_color_start, toolbar::colors::SURFACE);
    assert_eq!(dense.bg_color_start, toolbar::colors::PRIMARY);
}

#[test]
fn toolbar_title() {
    assert_eq!(toolbar_title::screen().texts(), ["Inbox"]);
}

#[test]
fn space() {
    let s = space::screen();
    assert!(near(label(&s, "B").x, 260.0), "pushed to the end");
}

#[test]
fn separator() {
    let s = separator::screen();
    let size = |id: &str| (by_id(&s, id)[0].rect[2], by_id(&s, id)[0].rect[3]);
    assert_eq!(size("across"), (1000.0, 1.0));
    assert_eq!(size("down"), (1.0, 40.0));
    let line = by_id(&s, "spaced")[0].rect[1];
    let over = label(&s, "Over");
    assert!(near(line - over.y - over.size * 1.3, 8.0), "spaced");
    assert!(near(label(&s, "Under").y - line, 9.0), "on both sides");
}

#[test]
fn heading() {
    let s = heading::screen();
    assert_eq!(s.texts(), ["Notes", "All of them", "Alone"]);
}

#[test]
fn section() {
    let s = section::screen();
    assert_eq!(s.texts(), ["Account", "Your details", "Inside"]);
}

#[test]
fn splitter() {
    use ruvi::NamedKey;
    let mut s = splitter::screen();
    // The page is 1000 wide; the bar is after the first pane.
    let bar = |s: &Screen<splitter::UiState>| label(s, "Right").x - 6.0;
    assert!(near(bar(&s), 506.0), "{}", bar(&s));
    s.drag_at((506.0, 5.0), (700.0, 5.0));
    let at = s.ui().page.at;
    assert!(near(at, 70.0), "measured across both panes: {at}");
    s.press(NamedKey::ArrowLeft);
    assert!(near(s.ui().page.at, at - 5.0), "the left key");
    s.drag_at((bar(&s), 5.0), (990.0, 5.0));
    assert_eq!(s.ui().page.at, 80.0, "max");
    let two = label(&s, "Two");
    let (x, y) = (two.x - 6.0, two.y + 5.0);
    s.drag_at((x, y), (700.0, y));
    assert_eq!(s.ui().page.off, 50.0, "disabled");
}
