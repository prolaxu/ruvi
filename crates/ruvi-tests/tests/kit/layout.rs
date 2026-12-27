use super::*;

page!(slide_transition, "slide-transition");
page!(intersection, "intersection");
page!(parallax, "parallax");
page!(splitter, "splitter");
page!(page, "page");
page!(layout, "layout");
page!(toolbar, "toolbar");
page!(toolbar_title, "toolbar-title");
page!(space, "space");
page!(separator, "separator");
page!(heading, "heading");
page!(section, "section");
page!(page_sticky, "page-sticky");
page!(page_scroller, "page-scroller");
page!(bar, "bar");
page!(window_bar, "window-bar");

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
    let mut s = s;
    s.resize(320.0, 800.0);
    assert_eq!(label(&s, "Content").x, 16.0, "less of it on a phone");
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
fn layout_with_the_drawer_on_the_right() {
    let mut s = layout::screen();
    s.ui_mut().page.other = true;
    s.update();
    assert_eq!(label(&s, "Main").x, 0.0);
    assert!(near(label(&s, "Right").x, 712.0));
    let lines = |s: &Screen<layout::UiState>| {
        let all = s.ui().boxes().iter();
        let all = all.filter(|b| b.bg_color_start == layout::colors::LINE && b.rect[2] > 0.0);
        all.map(|b| (b.rect[2], b.rect[3])).collect::<Vec<_>>()
    };
    let shown = lines(&s);
    assert_eq!(shown.len(), 2, "none over a footer that isn't there");
    assert_eq!(shown[0], (1000.0, 1.0));
    assert!(shown[1].0 == 1.0 && shown[1].1 > 700.0, "{shown:?}");
    s.resize(320.0, 800.0);
    assert!(!s.shows("Right") && s.shows("Main"));
    assert_eq!(lines(&s), [(320.0, 1.0)]);
}

#[test]
fn layout_with_only_a_page() {
    let mut s = layout::screen();
    s.ui_mut().page.bare = true;
    s.update();
    assert_eq!(label(&s, "Only a page").x, 0.0, "no room kept for a drawer");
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
    assert_eq!(label(&s, "Inbox").x, 16.0);
    assert_eq!(label(&s, "Under it").x, 60.0, "inset");
}

#[test]
fn toolbar_on_a_phone() {
    let mut s = toolbar::screen();
    let many = |s: &Screen<toolbar::UiState>| by_id(s, "many")[0].rect[3];
    assert_eq!(many(&s), 56.0, "one line, if they fit");
    s.resize(320.0, 800.0);
    s.check();
    let long = by_id(&s, "long")[0].rect;
    assert_eq!(long[3], 56.0);
    let share = around(&s, "Share").rect;
    assert!(share[0] + share[2] <= 304.5, "in the window: {share:?}");
    assert!(share[2] > 40.0, "a button keeps its size: {share:?}");
    assert!(many(&s) > 90.0, "a second line: {}", many(&s));
    assert!(label(&s, "Five").y > label(&s, "One").y + 30.0);
}

#[test]
fn toolbar_title() {
    assert_eq!(toolbar_title::screen().texts(), ["Inbox"]);
}

#[test]
fn space() {
    let s = space::screen();
    assert!(near(label(&s, "B").x, 260.0), "pushed to the end");
    let (tall, bottom) = (by_id(&s, "tall")[0].rect, label(&s, "Bottom"));
    let end = bottom.y + bottom.size * 1.3;
    assert!(near(end, tall[1] + 200.0), "in a column too: {end}");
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
    let inset = by_id(&s, "inset")[0];
    assert_eq!((inset.rect[0], inset.rect[2]), (16.0, 968.0));
    assert_eq!(inset.rect[3], 3.0, "size");
    assert_eq!(inset.bg_color_start, separator::colors::NEGATIVE);
    let item = by_id(&s, "item")[0].rect;
    assert_eq!((item[0], item[2]), (60.0, 940.0), "from an item's text on");
    let [x, y, w, h] = by_id(&s, "between")[0].rect;
    assert_eq!((w, h), (2.0, 24.0), "vertical, inset");
    let b = label(&s, "B");
    assert!(near(b.x, x + 10.0) && y > b.y, "spaced");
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

/// Where the splitter named `name` is, by what a screen reader is told.
fn reads(s: &mut Screen<splitter::UiState>, name: &str) -> String {
    let all = s.read_out();
    let line = all
        .lines()
        .find(|l| l.contains(&format!("slider \"{name}\"")));
    line.unwrap_or_else(|| panic!("no {name}: {all}"))
        .trim()
        .to_string()
}

#[test]
fn splitter_keys_and_readers() {
    use ruvi::NamedKey;
    let mut s = splitter::screen();
    s.press(NamedKey::Tab);
    s.press(NamedKey::ArrowRight);
    assert_eq!(s.ui().page.at, 55.0);
    s.press(NamedKey::Home);
    assert_eq!(s.ui().page.at, 20.0, "min");
    s.press(NamedKey::ArrowLeft);
    assert_eq!(s.ui().page.at, 20.0);
    s.press(NamedKey::End);
    assert_eq!(s.ui().page.at, 80.0, "max");
    s.press(NamedKey::Tab);
    s.press(NamedKey::ArrowDown);
    assert_eq!(s.ui().page.high, 30.0, "the disabled one is passed over");
    s.reader_set("Height", "65");
    assert_eq!(s.ui().page.high, 65.0);
    s.reader_step("Height", false);
    assert_eq!(s.ui().page.high, 60.0);
    // With `reverse`, it hears where the bar is.
    assert_eq!(reads(&mut s, "Side"), "slider \"Side\" = 50");
    s.reader_step("Side", true);
    assert_eq!(s.ui().page.side, 184.0);
    assert_eq!(reads(&mut s, "Side"), "slider \"Side\" = 66, focused");
    s.reader_set("Side", "10");
    assert_eq!(s.ui().page.side, 184.0, "doesn't jump");
    s.reader_set("Back", "40");
    assert_eq!(s.ui().page.back, 60.0);
    // One the page sets out of its limits.
    s.ui_mut().page.at = 500.0;
    s.update();
    assert_eq!(reads(&mut s, "Resize"), "slider \"Resize\" = 80");
    assert!(
        near(label(&s, "Right").x, 812.0),
        "{}",
        label(&s, "Right").x
    );
}

#[test]
fn splitter_above_each_other() {
    let mut s = splitter::screen();
    let top = label(&s, "Upper").y;
    assert!(
        near(label(&s, "Lower").y, top + 56.0),
        "25% of 200, and half the bar"
    );
    s.drag_at((500.0, top + 50.0), (500.0, top + 120.0));
    assert!(near(s.ui().page.high, 60.0), "{}", s.ui().page.high);
    s.drag_at((500.0, top + 120.0), (500.0, top + 400.0));
    assert_eq!(s.ui().page.high, 90.0, "max");
}

#[test]
fn splitter_in_pixels_from_the_end() {
    let mut s = splitter::screen();
    assert!(near(label(&s, "Side").x, 800.0), "{}", label(&s, "Side").x);
    s.resize(600.0, 800.0);
    assert!(
        near(label(&s, "Side").x, 400.0),
        "as wide in another window"
    );
    let y = label(&s, "Side").y + 5.0;
    s.drag_at((394.0, y), (374.0, y));
    assert!(near(s.ui().page.side, 220.0), "{}", s.ui().page.side);
    // Past the limit and back: the bar waits for the pointer.
    s.hold((374.0, y), (274.0, y));
    assert_eq!(s.ui().page.side, 250.0);
    s.point_at(354.0, y);
    s.let_go();
    assert!(near(s.ui().page.side, 240.0), "{}", s.ui().page.side);
    s.press(ruvi::NamedKey::ArrowLeft);
    assert_eq!(s.ui().page.side, 250.0, "the bar goes left, the pane grows");
}

#[test]
fn splitter_panel_and_reverse() {
    let mut s = splitter::screen();
    let code = label(&s, "Code").y;
    assert!(near(label(&s, "Output").y, code + 106.0));
    s.drag_at((500.0, code + 100.0), (500.0, code + 80.0));
    assert!(near(s.ui().page.panel, 120.0), "{}", s.ui().page.panel);
    let first = label(&s, "First").y;
    assert!(near(label(&s, "Second").y, first + 66.0));
    s.drag_at((500.0, first + 60.0), (500.0, first + 100.0));
    assert!(near(s.ui().page.top, 100.0), "{}", s.ui().page.top);
    let (x, y) = (label(&s, "Narrow").x, label(&s, "Narrow").y + 5.0);
    assert!(near(x, 700.0), "{x}");
    s.drag_at((694.0, y), (400.0, y));
    assert!(near(s.ui().page.back, 60.0), "{}", s.ui().page.back);
}

/// Where the box with this `id` is drawn.
fn drawn<V: ruvi::View>(s: &Screen<V>, id: &str) -> [f32; 4] {
    let ids = s.ui().meta().box_ids;
    let i = ids.iter().position(|b| *b == Some(id)).expect(id);
    s.drawn()[i].rect
}

#[test]
fn page_sticky() {
    let mut s = page_sticky::screen();
    let places = |s: &Screen<page_sticky::UiState>| {
        let all = [
            "top_left",
            "top",
            "top_right",
            "left",
            "center",
            "right",
            "bottom_left",
            "bottom",
            "bottom_right",
        ];
        all.map(|p| {
            let [x, y, w, h] = drawn(s, &format!("p_{p}"));
            assert_eq!((w, h), (40.0, 40.0), "{p}");
            (x, y)
        })
    };
    let at = places(&s);
    assert_eq!(at[..3], [(10.0, 20.0), (150.0, 20.0), (290.0, 20.0)]);
    assert_eq!(at[3..6], [(10.0, 180.0), (150.0, 180.0), (290.0, 180.0)]);
    assert_eq!(at[6..], [(0.0, 360.0), (150.0, 340.0), (300.0, 360.0)]);
    s.point_at(100.0, 100.0);
    s.wheel(700.0);
    assert!(s.place_of("Text").unwrap().y < -600.0);
    assert_eq!(places(&s), at, "while the rest scrolls");
    s.click("Add");
    assert_eq!(s.ui().page.added, 1);
}

#[test]
fn page_sticky_from_side_to_side() {
    let mut s = page_sticky::screen();
    s.ui_mut().page.wide = true;
    s.update();
    let y = drawn(&s, "wide")[1];
    assert_eq!(drawn(&s, "w_top"), [5.0, y, 330.0, 20.0]);
    assert_eq!(drawn(&s, "w_bottom"), [0.0, y + 180.0, 340.0, 20.0]);
    assert_eq!(drawn(&s, "w_left"), [0.0, y + 30.0, 20.0, 170.0]);
    assert_eq!(drawn(&s, "w_right"), [318.0, y, 20.0, 170.0]);
}

#[test]
fn page_scroller() {
    let mut s = page_scroller::screen();
    assert!(!s.read_out().contains("Back to top"));
    s.point_at(100.0, 100.0);
    s.wheel(300.0);
    assert!(!s.read_out().contains("Back to top"), "not beyond it yet");
    s.wheel(200.0);
    assert!(s.read_out().contains("Back to top"), "{}", s.read_out());
    // In the corner, 18 from both sides, however far it scrolls.
    s.click_at(300.0 - 18.0 - 20.0, 400.0 - 18.0 - 20.0);
    s.wait(2.0);
    assert_eq!((s.ui().page.y, s.ui().page.times), (0.0, 1));
    assert!(!s.read_out().contains("Back to top"));
    s.wheel(900.0);
    s.click_at(100.0, 400.0 - 18.0 - 20.0);
    s.wait(2.0);
    assert!(s.ui().page.y > 800.0, "beside the button is no button");
    s.reader_press("Back to top");
    s.wait(2.0);
    assert_eq!(s.ui().page.y, 0.0);
}

#[test]
fn page_scroller_to_the_end() {
    let mut s = page_scroller::screen();
    // There from the start: the end is far.
    let new = drawn(&s, "newest");
    assert_eq!(new, [8.0, 700.0 - 4.0 - 32.0, 284.0, 32.0]);
    s.reader_press("Newest");
    s.wait(2.0);
    assert_eq!(s.ui().page.chat, 1700.0);
    assert!(!s.shows("New messages"));
}

#[test]
fn bar() {
    let mut s = bar::screen();
    assert_eq!((drawn(&s, "usual")[3], drawn(&s, "low")[3]), (32.0, 24.0));
    let bg = |s: &Screen<bar::UiState>, id: &str| {
        let ids = s.ui().meta().box_ids;
        let i = ids.iter().position(|b| *b == Some(id)).expect(id);
        s.drawn()[i].bg_color_start
    };
    assert!(bg(&s, "on_dark")[0] > 0.9 && bg(&s, "on_light")[0] < 0.1);
    assert_eq!(bg(&s, "own"), bar::colors::SURFACE);
    let dark = bg(&s, "usual");
    ruvi::theme::set(ruvi::theme::Mode::Light);
    s.update();
    s.wait(1.0);
    assert!(
        dark[0] > 0.9 && bg(&s, "usual")[0] < 0.1,
        "darker in light mode"
    );
    ruvi::theme::set(ruvi::theme::Mode::Dark);
    s.resize(320.0, 800.0);
    assert_eq!(drawn(&s, "own")[2], 320.0);
    assert!(s.read_out().contains("toolbar"), "{}", s.read_out());
}

#[test]
fn window_bar() {
    let mut s = window_bar::screen();
    let frameless = [window_bar::WINDOW, bar::WINDOW].map(|w| w.frameless);
    assert_eq!(frameless, [true, false]);
    assert_eq!((drawn(&s, "usual")[3], drawn(&s, "low")[3]), (36.0, 28.0));
    assert_eq!((by_id(&s, "own")[0]).bg_color_start, bar::colors::SURFACE);
    let out = s.read_out();
    assert!(out.contains("toolbar \"Notes\""), "{out}");
    let count = |what: &str| out.matches(what).count();
    assert_eq!(
        ["Minimize", "Maximize", "Close"].map(|w| count(&format!("button \"{w}\""))),
        [3, 3, 4],
        "{out}"
    );
    // Two clicks on it make it big, and on its button once more.
    s.click("Notes");
    assert!(!s.window().maximized);
    s.click("Notes");
    assert!(s.window().maximized);
    assert!(s.read_out().contains("button \"Restore\""));
    s.wait(0.1);
    s.click("Notes");
    assert!(s.window().maximized, "a third click is only one");
    s.wait(1.0);
    s.click("Notes");
    assert!(s.window().maximized, "two slow clicks are not a double one");
    s.wait(1.0);
    s.click("Low");
    s.click("Low");
    assert!(s.window().maximized, "not without the button");
    // Dragging it moves the window, and clicks nothing.
    let at = super::lists::middle(&s, "File");
    s.drag_at(at, (at.0 + 60.0, at.1 + 40.0));
    assert!(s.window().moved);
    assert_eq!(s.ui().page.menu, 0);
    s.click("File");
    assert_eq!(s.ui().page.menu, 1);
    let own = label(&s, "A title that is much longer than the window it is in could ever be, so that some of it is cut off at the end");
    assert_eq!(own.color, window_bar::colors::NEGATIVE);
    // However long the title is, the buttons are at the end.
    s.resize(320.0, 800.0);
    let [x, y, w, h] = drawn(&s, "own");
    assert_eq!((x, w), (0.0, 320.0));
    s.click_at(w - 5.0, y + h / 2.0);
    assert!(s.exited());
}

#[test]
fn window_bar_buttons() {
    use ruvi::NamedKey;
    // The title isn't one of them; what is in the slot is.
    let mut s = window_bar::screen();
    s.press(NamedKey::Tab);
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.menu, 1);
    s.press(NamedKey::Tab);
    s.press(NamedKey::Enter);
    assert!(s.window().minimized && !s.window().maximized);
    s.press(NamedKey::Tab);
    s.press(NamedKey::Enter);
    assert!(s.window().maximized && !s.exited());
    s.press(NamedKey::Tab);
    s.press(NamedKey::Enter);
    assert!(s.exited());
}

/// The app is asked first, as by the button of the system's title bar.
#[test]
fn window_bar_asks_before_it_closes() {
    use ruvi::testing::Screen;
    struct Unsaved;
    impl ruvi::App<window_bar::UiState> for Unsaved {
        fn close(&mut self, ui: &mut window_bar::UiState, ctl: &mut ruvi::Control) {
            ui.page.menu = 7;
            ctl.stay_open();
        }
    }
    let mut s = Screen::with_app(window_bar::UiState::new(), Unsaved);
    for _ in 0..4 {
        s.press(ruvi::NamedKey::Tab);
    }
    s.press(ruvi::NamedKey::Enter);
    assert_eq!((s.ui().page.menu, s.exited()), (7, false));
}

#[test]
fn a_slide_transition_opens_and_closes() {
    let mut s = slide_transition::screen();
    let below = |s: &Screen<slide_transition::UiState>| s.place_of("Below").expect("it").y;
    // Without `appear` it is open from the start.
    assert!(!s.shows("Opens at the start"));
    let begins = below(&s);
    s.wait(0.01);
    assert!(s.shows("Opens at the start"));
    assert!(below(&s) > begins, "and this one opens now");
    assert!(s.shows("Open from the start"));
    let closed = below(&s);
    assert!(!s.shows("More of it"));
    s.with_motion();
    s.click("Toggle");
    s.wait(0.0);
    s.wait(0.1);
    let on_the_way = below(&s);
    s.wait(0.1);
    s.wait(0.2);
    s.wait(0.2);
    let open = below(&s);
    assert!(
        closed < on_the_way && on_the_way < open,
        "{closed} {on_the_way} {open}"
    );
    assert_eq!((open - closed).round(), 80.0);
    assert_eq!(s.ui().page.log, "shown ");
    // What grows in it is seen at once.
    s.ui_mut().page.grown = true;
    s.update();
    assert_eq!((below(&s) - closed).round(), 120.0);
    s.click("Toggle");
    for _ in 0..4 {
        s.wait(0.2);
    }
    assert_eq!(below(&s), closed);
    assert!(!s.shows("More of it"));
    assert_eq!(s.ui().page.log, "shown hidden ");
}

#[test]
fn a_slide_transition_with_less_motion() {
    let mut s = slide_transition::screen();
    s.wait(0.01);
    let closed = s.place_of("Below").expect("it").y;
    s.click("Toggle");
    s.wait(0.01);
    s.wait(0.01);
    assert_eq!((s.place_of("Below").expect("it").y - closed).round(), 80.0);
}

#[test]
fn an_intersection_keeps_content_out() {
    let mut s = intersection::screen();
    assert!(s.shows("Near the top") && !s.shows("Far down") && !s.shows("Only once"));
    assert!(s.shows("Always"), "keep");
    assert_eq!(s.ui().page.log, "top:true ");
    let at = |s: &mut Screen<intersection::UiState>, y: f32| {
        s.ui_mut().page.to(y);
        s.update();
        s.wait(0.05);
        s.wait(0.05);
    };
    at(&mut s, 700.0);
    // 100 pixels before it is seen, by its margin.
    assert!(s.shows("Far down") && !s.shows("Near the top"));
    at(&mut s, 5000.0);
    assert!(s.shows("Only once"));
    at(&mut s, 0.0);
    assert!(s.shows("Near the top") && !s.shows("Far down") && s.shows("Only once"));
    assert_eq!(s.ui().page.log, "top:true top:false top:true ");
}

#[test]
fn a_parallax_goes_slower() {
    let mut s = parallax::screen();
    s.check();
    let y = |s: &Screen<parallax::UiState>| {
        let i = s.ui().meta().images[0].index;
        s.drawn()[i].rect[1]
    };
    let from = y(&s);
    s.wheel(100.0);
    s.settle();
    let moved = from - y(&s);
    assert!(moved > 20.0 && moved < 95.0, "{moved}");
    assert!(s.shows("On top of it") && s.read_out().contains("image \"A lake\""));
}
