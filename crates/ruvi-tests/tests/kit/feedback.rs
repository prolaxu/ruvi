use super::*;

page!(banner, "banner");
page!(linear_progress, "linear-progress");
page!(skeleton, "skeleton");
page!(spinner_dots, "spinner-dots");
page!(spinner_bars, "spinner-bars");
page!(spinner_grid, "spinner-grid");
page!(spinner_ios, "spinner-ios");
page!(spinner_puff, "spinner-puff");
page!(spinner_orbit, "spinner-orbit");
page!(loading_bar, "loading-bar");
page!(loading, "loading");
page!(spinner, "spinner");
page!(circular_progress, "circular-progress");
page!(inner_loading, "inner-loading");

#[test]
fn banner() {
    let mut s = banner::screen();
    assert!(s.shows("Saved"));
    let tint = around(&s, "Saved").bg_color_start;
    assert_eq!(tint[..3], banner::colors::POSITIVE[..3]);
    assert!(label(&s, "Undo").x > 800.0, "the action is at the end");
    s.click("Undo");
    assert_eq!(s.ui().page.undone, 1, "the action slot");
    let (saved, slow) = (around(&s, "Saved"), around(&s, "Slow"));
    assert!(slow.rect[3] < saved.rect[3], "dense");
    let icon = s.ui().texts().iter().find(|t| t.weight == 0);
    assert_eq!(icon.map(|t| t.color), Some(banner::colors::WARNING));
}

#[test]
fn linear_progress() {
    let mut s = linear_progress::screen();
    for (done, width) in [(0.25, 50.0), (1.0, 200.0), (7.0, 200.0)] {
        s.ui_mut().page.done = done;
        s.update();
        let [track, bar, ..] = by_id(&s, "bar") else {
            panic!("a track and a bar")
        };
        assert_eq!((track.rect[2], track.rect[3]), (200.0, 8.0));
        assert!(near(bar.rect[2], width), "{done}: {}", bar.rect[2]);
        assert!(track.style[0] > 0.0, "rounded");
    }
    let [track, bar, ..] = by_id(&s, "red") else {
        panic!("a track and a bar")
    };
    assert_eq!(track.bg_color_start, linear_progress::colors::POSITIVE);
    assert_eq!(bar.bg_color_start, linear_progress::colors::NEGATIVE);
    assert_eq!((track.style[0], bar.style[0]), (0.0, 0.0), "square ends");
}

#[test]
fn skeleton() {
    let s = skeleton::screen();
    let size = |id: &str| (by_id(&s, id)[0].rect[2], by_id(&s, id)[0].rect[3]);
    assert_eq!(size("line"), (120.0, 14.0));
    assert_eq!(size("rect").1, 96.0);
    assert_eq!(size("circle"), (40.0, 40.0));
    let index = |id: &str| s.ui().meta().box_ids.iter().position(|b| *b == Some(id));
    let fades = |id: &str| {
        s.ui()
            .meta()
            .effects
            .iter()
            .any(|e| Some(e.index) == index(id))
    };
    assert!(fades("line") && !fades("still"));
}

#[test]
fn spinner() {
    let s = spinner::screen();
    let (plain, big) = (by_id(&s, "plain")[0], by_id(&s, "big")[0]);
    assert_eq!(
        (plain.rect[2], plain.rect[3], plain.extra[0]),
        (24.0, 24.0, 3.0)
    );
    assert_eq!((big.rect[2], big.rect[3], big.extra[0]), (40.0, 40.0, 5.0));
    assert_eq!(big.border_color, spinner::colors::NEGATIVE);
    assert!(plain.extra[3] > 0.0 && s.ui().meta().effects.len() == 2);
}

#[test]
fn circular_progress() {
    let mut s = circular_progress::screen();
    for (done, arc) in [(0.25, 0.25), (1.0, 1.0), (7.0, 1.0)] {
        s.ui_mut().page.done = done;
        s.update();
        let [track, ring, ..] = by_id(&s, "job") else {
            panic!("a track and a ring")
        };
        assert_eq!((track.rect, track.rect[2]), (ring.rect, 60.0));
        assert_eq!((ring.extra[0], ring.extra[3]), (6.0, arc));
        assert_eq!(track.border_color, circular_progress::colors::SURFACE);
        assert_eq!(ring.border_color, circular_progress::colors::POSITIVE);
    }
    s.ui_mut().page.done = 0.5;
    s.update();
    assert!(s.shows("50"), "what it holds");
    assert_eq!(s.ui().meta().effects.len(), 1, "only the busy one turns");
}

#[test]
fn banner_props() {
    let mut s = banner::screen();
    let long = "A longer text about what happened just now";
    assert_eq!(around(&s, long).style[0], 0.0, "not rounded");
    assert!(s.shows("Inside"));
    assert!(label(&s, "Me").x < label(&s, long).x, "the avatar slot");
    let out = s.read_out();
    assert!(out.contains("status\n  text \"Saved\""), "{out}");

    let other = "Another text about what happened just now";
    let above = |s: &Screen<banner::UiState>, text, button| {
        label(s, text).y + label(s, text).size < label(s, button).y
    };
    assert!(!above(&s, other, "Below"), "beside the text");
    s.resize(320.0, 800.0);
    s.check();
    assert!(above(&s, other, "Below"), "no room for both");
    let [x, _, w, _] = by_id(&s, "beside")[0].rect;
    let text = label(&s, long);
    assert!(x > text.x && x + w <= 304.0, "inline-actions: {x} {w}");
}

#[test]
fn linear_progress_props() {
    let mut s = linear_progress::screen();
    for (done, width) in [(0.5, 100.0), (3.0, 200.0), (f32::NAN, 0.0)] {
        s.ui_mut().page.done = done;
        s.update();
        let [track, buffer, bar, ..] = by_id(&s, "film") else {
            panic!("a track, a buffer and a bar")
        };
        assert_eq!(track.bg_color_start, linear_progress::colors::SURFACE);
        assert!(near(buffer.rect[2], width), "{done}: {}", buffer.rect[2]);
        assert!(near(bar.rect[2], 50.0) && bar.rect[0] == buffer.rect[0]);
        assert!(buffer.bg_color_start[3] < bar.bg_color_start[3]);
        assert_eq!(by_id(&s, "bar")[1].rect[2], width, "{done}");
        s.ui_mut().page.done = 0.0;
    }
    let [track, bar, ..] = by_id(&s, "back") else {
        panic!("a track and a bar")
    };
    let right = |b: &BoxInstance| b.rect[0] + b.rect[2];
    assert_eq!((bar.rect[2], right(bar)), (50.0, right(track)), "reverse");
    assert_eq!(s.ui().meta().effects.len(), 1, "only the busy one pulses");
    let out = s.read_out();
    assert!(out.contains("progressindicator \"Copying\""), "{out}");
    assert!(out.contains("progressindicator = 50"), "{out}");
}

#[test]
fn circular_progress_range() {
    let mut s = circular_progress::screen();
    let turns = |s: &Screen<circular_progress::UiState>| by_id(s, "range")[2].extra[3];
    for (done, arc, says) in [
        (20.0, 0.5, "50%"),
        (5.0, 0.0, "0%"),
        (99.0, 1.0, "100%"),
        (f32::NAN, 0.0, "0%"),
    ] {
        s.ui_mut().page.done = done;
        s.update();
        assert!(s.shows(says), "{done}: {:?}", s.texts());
        assert!((turns(&s) - arc).abs() < 0.001, "{done}: {}", turns(&s));
        s.ui_mut().page.done = 10.0;
        s.update();
    }
    let [track, center, ..] = by_id(&s, "range") else {
        panic!("a track and its center")
    };
    assert_eq!(track.border_color, circular_progress::colors::NEGATIVE);
    assert_eq!(center.bg_color_start, circular_progress::colors::DARK);
    assert_eq!((track.rect[2], center.rect[2]), (48.0, 38.0));
    assert_eq!(label(&s, "0%").size, 15.0);
}

#[test]
fn skeleton_kinds() {
    let mut s = skeleton::screen();
    let size = |id: &str| (by_id(&s, id)[0].rect[2], by_id(&s, id)[0].rect[3]);
    assert_eq!(size("tall").1, 60.0, "height");
    let tall = by_id(&s, "tall")[0];
    assert_eq!(
        (tall.style[0], tall.extra[0]),
        (0.0, 1.0),
        "square, bordered"
    );
    assert_eq!(size("btn"), (96.0, 40.0));
    assert_eq!(size("chip"), (80.0, 32.0));
    assert_eq!(size("badge"), (48.0, 20.0));
    assert_eq!(size("avatar"), (40.0, 40.0));
    assert_eq!(size("input").1, 42.0);
    assert_eq!(size("checkbox"), (18.0, 18.0));
    assert_eq!(size("toggle"), (38.0, 22.0));
    assert_eq!(s.read_out(), "", "nothing to say");
}

#[test]
fn spinner_is_read() {
    let mut s = spinner::screen();
    assert!(s.read_out().contains("progressindicator \"Loading\""));
}

#[test]
fn inner_loading() {
    let mut s = inner_loading::screen();
    s.click("Under");
    assert_eq!(s.ui().page.clicked, 1);
    assert!(!s.shows("Loading files"));
    s.ui_mut().page.loading = true;
    s.update();
    assert_eq!(by_id(&s, "cover")[0].rect, by_id(&s, "covered")[0].rect);
    s.click("Under");
    s.click("Loading files");
    assert_eq!(s.ui().page.clicked, 1, "clicks don't get through");
    s.click("Beside");
    assert_eq!(s.ui().page.clicked, 11);
    let wheel = by_id(&s, "cover")[1];
    assert_eq!((wheel.rect[2], wheel.rect[3]), (30.0, 30.0));
    assert_eq!(wheel.border_color, inner_loading::colors::POSITIVE);
    assert!(s.shows("My own"), "instead of the spinner");
    let out = s.read_out();
    assert!(out.contains("text \"Loading files\""), "{out}");
    s.ui_mut().page.loading = false;
    s.update();
    s.click("Under");
    assert_eq!(s.ui().page.clicked, 12);
}

/// One that is there, and one of another size and color.
macro_rules! spinners {
    ($($module:ident $boxes:literal,)*) => {$(
        let mut s = $module::screen();
        s.check();
        let out = s.read_out();
        assert_eq!(out.matches("progressindicator \"Loading\"").count(), 2, "{out}");
        assert!(!out.contains("value"), "nobody knows how long: {out}");
        let red = $module::colors::NEGATIVE;
        let big = by_id(&s, "big")[0];
        assert_eq!((big.rect[2], big.rect[3]), (50.0, 50.0));
        let parts = s.ui().boxes().iter().filter(|b| b.rect[2] > 0.0);
        let parts = parts.filter(|b| b.bg_color_start == red || b.border_color == red);
        assert_eq!(parts.count(), $boxes, stringify!($module));
    )*};
}

/// The first box of a color, at two moments.
macro_rules! moves {
    ($($module:ident)*) => {$(
        let mut s = $module::screen();
        let blue = $module::colors::PRIMARY;
        let look = |s: &Screen<$module::UiState>| {
            let mine = |b: &&ruvi::BoxInstance| b.bg_color_start[..3] == blue[..3];
            let b = s.drawn().iter().find(mine).expect(stringify!($module));
            (b.rect, b.bg_color_start[3])
        };
        let still = look(&s);
        s.wait(0.3);
        assert_eq!(look(&s), still, "less motion");
        s.with_motion();
        s.wait(0.3);
        let then = look(&s);
        s.wait(0.2);
        assert_ne!(look(&s), then, stringify!($module));
    )*};
}

#[test]
fn spinners_move() {
    moves!(spinner_dots spinner_bars spinner_grid spinner_ios);
}

#[test]
fn a_spinner_out_of_sight_rests() {
    let mut s = spinner_dots::screen();
    s.with_motion();
    assert!(s.keeps_drawing());
    // The other one is further down in the list.
    s.ui_mut().page.gone = true;
    s.update();
    assert!(!s.keeps_drawing());
    ruvi::scroll_to("list", f32::MAX);
    s.update();
    assert!(s.keeps_drawing());
}

#[test]
fn spinners_of_other_kinds() {
    spinners! {
        spinner_dots 3,
        spinner_bars 4,
        spinner_grid 9,
        spinner_ios 8,
        spinner_puff 2,
        spinner_orbit 2,
    }
}

#[test]
fn a_loading_bar_from_code() {
    let mut s = loading_bar::screen();
    let bar = |s: &mut Screen<loading_bar::UiState>| {
        let out = s.read_out();
        out.lines()
            .find(|l| l.contains("progressindicator"))
            .map(str::to_string)
    };
    assert_eq!(bar(&mut s), None);
    s.click("Load");
    let b = bar(&mut s).expect("the bar");
    assert!(!b.contains('0'), "how far it is isn't known: {b}");
    let first = s.ui().loading_bar_1.done;
    s.wait(0.4);
    s.wait(0.4);
    assert!(s.ui().loading_bar_1.done > first, "it creeps on");
    s.click("Half");
    assert!(bar(&mut s).expect("the bar").contains("50"));
    s.wait(5.0);
    assert_eq!(s.ui().loading_bar_1.done, 0.5, "it was told");
    // Two are on their way, and one comes.
    s.click("Load");
    s.click("Done");
    assert!(bar(&mut s).is_some());
    s.click("Done");
    assert_eq!(s.ui().loading_bar_1.done, 1.0);
    s.wait(0.4);
    assert_eq!(bar(&mut s), None);
    assert_eq!(s.ui().page.log, "start stop ");
    s.click("Done");
    assert_eq!(bar(&mut s), None, "one too many does nothing");
}

#[test]
fn a_loading_bar_from_state() {
    let mut s = loading_bar::screen();
    s.ui_mut().page.news = true;
    s.update();
    assert_eq!((s.ui().side.part, s.ui().loading_bar_1.part), (1.0, 0.0));
    let red = |s: &Screen<loading_bar::UiState>| {
        let all = s.ui().boxes().iter();
        let mut all = all.filter(|b| b.bg_color_start == loading_bar::colors::NEGATIVE);
        all.next().expect("the line").rect
    };
    let [x, y, w, h] = red(&s);
    assert!(
        x == 0.0 && w == 5.0 && h > 10.0 && y + h == 800.0,
        "{y} {h}"
    );
    s.ui_mut().page.news = false;
    s.update();
    s.wait(0.4);
    assert_eq!(s.ui().side.part, 0.0);
}

#[test]
fn a_cover_over_the_window() {
    let mut s = loading::screen();
    s.click("Show");
    // Not at once, by its delay. The other one has none.
    let on = |s: &Screen<loading::UiState>| s.count("Working on it");
    assert_eq!(on(&s), 1);
    s.wait(0.6);
    assert_eq!(on(&s), 2);
    s.press(ruvi::NamedKey::Escape);
    let page = s.place_of("Page").expect("the page");
    s.click_at(page.x + 2.0, page.y + 2.0);
    assert_eq!(
        (on(&s), s.ui().page.clicks),
        (2, 0),
        "it stays, and nothing gets through"
    );
    assert!(s.read_out().contains("\"Working on it\""));
    ruvi::loading::hide();
    s.update();
    assert_eq!(on(&s), 0);
    s.click("Page");
    assert_eq!(s.ui().page.clicks, 1);
    s.ui_mut().page.saving = true;
    s.update();
    assert_eq!(label(&s, "Saving").color, loading::colors::POSITIVE);
    s.ui_mut().page.saving = false;
    s.update();
    assert!(!s.shows("Saving"));
}

#[test]
fn an_endless_bar_tells_no_number() {
    let mut s = linear_progress::screen();
    let out = s.read_out();
    let bars: Vec<_> = out
        .lines()
        .filter(|l| l.contains("progressindicator"))
        .collect();
    let none = bars
        .iter()
        .filter(|l| !l.contains(char::is_numeric))
        .count();
    assert!(none >= 1 && none < bars.len(), "{out}");
}
