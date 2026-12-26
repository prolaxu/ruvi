use super::by_id;
use ruvi::testing::Screen;
use ruvi::{NamedKey, View};

page!(slider, "slider");
page!(range, "range");
page!(more, "more-sliders");
page!(marked, "marked-sliders");

#[test]
fn slider() {
    let mut s = slider::screen();
    for (at, volume) in [(0.5, 25), (0.52, 25), (0.58, 30), (3.0, 50), (-1.0, 0)] {
        s.drag("Volume", at);
        assert_eq!(s.ui().page.volume, volume, "{at}: steps of 5, 0 to 50");
        assert!(s.shows(&volume.to_string()));
    }
    for (at, zoom) in [
        (0.35, "1.7"),
        (0.0, "1"),
        (0.5, "2"),
        (0.85, "2.7"),
        (1.0, "3"),
    ] {
        s.drag("Zoom", at);
        assert!(s.shows(zoom), "{at}: {zoom} in {:?}", s.texts());
    }
    let red = slider::colors::NEGATIVE;
    assert!(s.ui().boxes().iter().any(|b| b.bg_color_start == red));
}

#[test]
fn range() {
    let mut s = range::screen();
    s.ui_mut().page.lo = 20.0;
    s.ui_mut().page.hi = 80.0;
    s.update();
    s.drag("Price", 0.3);
    assert_eq!(
        (s.ui().page.lo, s.ui().page.hi),
        (30.0, 80.0),
        "the nearer end"
    );
    s.drag("Price", 0.9);
    assert_eq!((s.ui().page.lo, s.ui().page.hi), (30.0, 90.0));

    s.drag("Year", 0.72);
    assert_eq!((s.ui().page.from, s.ui().page.to), (2000.0, 2015.0), "step");
    s.drag("Year", 0.3);
    s.drag("Year", 5.0);
    assert_eq!((s.ui().page.from, s.ui().page.to), (2005.0, 2020.0), "max");
    s.drag("Year", -5.0);
    assert_eq!(s.ui().page.from, 2000.0, "min");
    let red = range::colors::NEGATIVE;
    let bar = s.ui().boxes().iter().find(|b| b.bg_color_start == red);
    assert_eq!(bar.map(|b| b.rect[2]), Some(1000.0), "all of it");
}

/// Every knob (a 16 by 16 box) is centered on a track, `n` on each.
fn knobs_centered<V: View>(s: &ruvi::testing::Screen<V>, n: usize) {
    let boxes = s.ui().boxes();
    let mid = |b: &ruvi::BoxInstance| b.rect[1] + b.rect[3] / 2.0;
    let tracks = boxes.iter().filter(|b| b.rect[2..] == [1000.0, 6.0]);
    let tracks: Vec<f32> = tracks.map(mid).collect();
    assert_eq!(tracks.len(), 3, "three sliders on the page");
    let knobs = boxes.iter().filter(|b| b.rect[2..] == [16.0, 16.0]);
    let knobs: Vec<f32> = knobs.map(mid).collect();
    let want: Vec<f32> = tracks.iter().flat_map(|t| vec![*t; n]).collect();
    assert_eq!(knobs, want);
}

#[test]
fn knobs_sit_on_the_track() {
    let mut s = slider::screen();
    s.ui_mut().page.volume = 25;
    s.update();
    knobs_centered(&s, 1);
    let mut s = range::screen();
    s.ui_mut().page.hi = 80.0;
    s.update();
    knobs_centered(&s, 2);
}

#[test]
fn values_out_of_bounds_stay_on_the_track() {
    let inside = |boxes: &[ruvi::BoxInstance]| {
        let knobs = boxes.iter().filter(|b| b.rect[2..] == [16.0, 16.0]);
        knobs.for_each(|b| {
            assert!(
                b.rect[0] >= -16.0 && b.rect[0] + 16.0 <= 1000.0,
                "{:?}",
                b.rect
            )
        });
    };
    for v in [-40, 500] {
        let mut s = slider::screen();
        s.ui_mut().page.volume = v;
        s.update();
        inside(s.ui().boxes());
    }
    let mut s = range::screen();
    (s.ui_mut().page.lo, s.ui_mut().page.hi) = (-50.0, 900.0);
    s.update();
    inside(s.ui().boxes());
}

#[test]
fn a_drag_keeps_the_knob_it_started_with() {
    let mut s = range::screen();
    (s.ui_mut().page.lo, s.ui_mut().page.hi) = (20.0, 60.0);
    s.update();
    s.drag_from("Price", 0.2, 0.55);
    assert_eq!((s.ui().page.lo, s.ui().page.hi), (55.0, 60.0));
    s.drag_from("Price", 0.55, 0.95);
    assert_eq!(
        (s.ui().page.lo, s.ui().page.hi),
        (60.0, 60.0),
        "to the other"
    );
    s.drag_from("Price", 0.7, 0.1);
    assert_eq!((s.ui().page.lo, s.ui().page.hi), (60.0, 60.0));
    s.drag_from("Price", 0.5, 0.1);
    assert_eq!((s.ui().page.lo, s.ui().page.hi), (10.0, 60.0));
}

#[test]
fn arrows_move_the_knob() {
    let mut s = slider::screen();
    s.drag("Volume", 0.5);
    for (key, volume) in [
        (NamedKey::ArrowRight, 30),
        (NamedKey::ArrowUp, 35),
        (NamedKey::ArrowLeft, 30),
        (NamedKey::ArrowDown, 25),
        (NamedKey::PageUp, 30),
        (NamedKey::PageDown, 25),
        (NamedKey::End, 50),
        (NamedKey::ArrowRight, 50),
        (NamedKey::Home, 0),
    ] {
        s.press(key);
        assert_eq!(s.ui().page.volume, volume, "{key:?}");
    }
    let mut s = range::screen();
    s.ui_mut().page.hi = 50.0;
    s.update();
    s.drag("Price", 0.8);
    s.press(NamedKey::ArrowLeft);
    assert_eq!((s.ui().page.lo, s.ui().page.hi), (0.0, 79.0));
    s.drag("Price", 0.1);
    s.press(NamedKey::ArrowRight);
    assert_eq!((s.ui().page.lo, s.ui().page.hi), (11.0, 79.0));
}

#[test]
fn disabled_sliders() {
    let mut s = slider::screen();
    let below = |at: ruvi::Rect| (500.0, at.y + at.h + 18.0);
    let (x, y) = below(s.place_of("Off").expect("shown"));
    s.click_at(x, y);
    s.press(NamedKey::ArrowRight);
    assert_eq!(s.ui().page.off, 0.0);
    let mut s = range::screen();
    s.ui_mut().page.hi = 50.0;
    s.update();
    let (x, y) = below(s.place_of("Off").expect("shown"));
    s.click_at(x, y);
    assert_eq!((s.ui().page.off, s.ui().page.hi), (0.0, 50.0));
}

#[test]
fn sliders_stay_within_their_inner_limits() {
    let mut s = more::screen();
    assert!(s.shows("20 dB"), "label-value");
    for (at, want) in [(0.02, 10.0), (0.95, 80.0), (0.4, 40.0)] {
        s.drag("Volume", at);
        assert_eq!(s.ui().page.volume, want, "{at}");
    }
    assert_eq!(s.ui().page.settled, 3, "@change when it is let go");
    s.press(NamedKey::End);
    s.press(NamedKey::ArrowRight);
    assert_eq!((s.ui().page.volume, s.ui().page.settled), (80.0, 5));
    s.press(NamedKey::Home);
    assert_eq!(s.ui().page.volume, 10.0);
}

#[test]
fn sliders_go_the_other_way_and_up() {
    let mut s = more::screen();
    s.drag("Back", 0.2);
    assert_eq!(s.ui().page.back, 80.0, "from the right");
    s.press(NamedKey::ArrowRight);
    assert_eq!(s.ui().page.back, 79.0, "the way the key points");
    s.press(NamedKey::ArrowUp);
    assert_eq!(s.ui().page.back, 80.0);
    let place = |s: &ruvi::testing::Screen<more::UiState>, id| {
        let all = by_id(s, id).iter();
        let track = *all
            .clone()
            .find(|b| b.rect[2..] == [6.0, 100.0])
            .expect("a track");
        let knob = *all
            .clone()
            .find(|b| b.rect[2..] == [16.0, 16.0])
            .expect("a knob");
        (track.rect, knob.rect[1] + 8.0)
    };
    for (id, at, want) in [("tall", 0.25, 75.0), ("drop", 0.25, 25.0)] {
        let ([x, y, ..], knob) = place(&s, id);
        assert!(
            (knob - y - if id == "tall" { 75.0 } else { 25.0 }).abs() <= 8.0,
            "{id}: {knob} {y}"
        );
        s.click_at(x + 3.0, y + 100.0 * at);
        let page = &s.ui().page;
        assert_eq!(
            if id == "tall" { page.tall } else { page.drop },
            want,
            "{id}"
        );
    }
    s.press(NamedKey::ArrowDown);
    assert_eq!(s.ui().page.drop, 26.0, "down goes on");
}

#[test]
fn sliders_take_odd_limits() {
    let mut s = more::screen();
    let at = s.place_of("Fixed").expect("shown");
    s.click_at(900.0, at.y + at.h + 18.0);
    assert_eq!(s.ui().page.fixed, 40.0, "read-only");
    assert!(
        s.read_out()
            .contains("slider \"Fixed\" = 40, disabled, read-only"),
        "{}",
        s.read_out()
    );
    // min over max.
    s.drag("Odd", 0.5);
    s.press(NamedKey::ArrowRight);
    assert_eq!(s.ui().page.odd, 3.0);
    s.drag("Free", 0.123);
    assert!(
        (s.ui().page.free - 0.123).abs() < 0.002,
        "any value: {}",
        s.ui().page.free
    );
    s.ui_mut().page.rows = vec![
        more::Line {
            at: 5.0,
            lo: 1.0,
            hi: 9.0,
        },
        more::Line {
            at: 5.0,
            lo: 1.0,
            hi: 9.0,
        },
    ];
    s.resize(320.0, 1200.0);
    s.drag("Row", 0.5);
    s.drag("Row range", 0.5);
    let row = &s.ui().page.rows[0];
    assert_eq!((row.at, row.lo, row.hi), (50.0, 1.0, 50.0));
    assert_eq!(s.ui().page.rows[1].hi, 9.0);
    s.check();
}

#[test]
fn a_range_moves_as_a_whole() {
    let mut s = more::screen();
    let ends = |s: &ruvi::testing::Screen<more::UiState>| (s.ui().page.lo, s.ui().page.hi);
    s.drag_from("Whole", 0.4, 0.6);
    assert_eq!(ends(&s), (40.0, 80.0));
    s.drag_from("Whole", 0.6, 1.5);
    assert_eq!(ends(&s), (60.0, 100.0), "as far as it goes");
    s.drag_from("Whole", 0.6, 0.5);
    assert_eq!(ends(&s), (50.0, 100.0), "a knob");
    assert_eq!(s.ui().page.ranged, 3);
    assert!(s.shows("50 to 100"));
    s.press(NamedKey::ArrowLeft);
    assert_eq!(ends(&s), (45.0, 100.0), "keys move one knob");
    s.press(NamedKey::Space);
    s.press(NamedKey::ArrowDown);
    assert_eq!(ends(&s), (45.0, 95.0), "Space goes to the other");
    for (key, hi) in [
        (NamedKey::PageDown, 85.0),
        (NamedKey::Home, 45.0),
        (NamedKey::End, 100.0),
        (NamedKey::PageUp, 100.0),
    ] {
        s.press(key);
        assert_eq!(ends(&s), (45.0, hi), "{key:?}");
    }
    // Both at the end: the lower one can still go back.
    (s.ui_mut().page.lo, s.ui_mut().page.hi) = (100.0, 100.0);
    s.update();
    s.drag_from("Whole", 1.0, 0.5);
    assert_eq!(ends(&s), (50.0, 100.0));
}

#[test]
fn a_range_keeps_its_distance() {
    let mut s = more::screen();
    let ends = |s: &ruvi::testing::Screen<more::UiState>| (s.ui().page.from, s.ui().page.to);
    s.drag_from("Apart", 0.4, 0.58);
    assert_eq!(ends(&s), (50.0, 60.0), "min-range");
    s.drag_from("Apart", 0.6, 0.95);
    assert_eq!(ends(&s), (50.0, 80.0), "max-range");
    let at = s.place_of("Locked").expect("shown");
    s.click_at(100.0, at.y + at.h + 18.0);
    assert_eq!(ends(&s), (50.0, 80.0), "read-only");
}

#[test]
fn knobs_of_any_size_are_centered_on_their_track() {
    let (track, knob) = (ruvi::color::hex("#010101"), ruvi::color::hex("#010102"));
    let mut s = more::screen();
    for (width, value) in [(1000.0, 25.0), (320.0, 0.0), (320.0, 100.0)] {
        s.ui_mut().page.tall = value;
        s.resize(width, 1600.0);
        let ids = [
            "up_1", "up_2", "up_3", "up_4", "on_1", "on_2", "on_3", "on_4", "on_5", "on_6",
        ];
        for (n, id) in ids.into_iter().enumerate() {
            // Upright, across is from left to right.
            let across = usize::from(n >= 4);
            let mid = |b: &ruvi::BoxInstance| b.rect[across] + b.rect[across + 2] / 2.0;
            let own = || by_id(&s, id).iter();
            let line = own()
                .find(|b| b.bg_color_start == track)
                .map(mid)
                .expect("a track");
            let knobs = own().filter(|b| b.bg_color_start == knob).map(mid);
            for at in knobs.take(if n >= 7 { 2 } else { 1 }) {
                assert!((at - line).abs() < 0.01, "{id} at {width}: {at}, on {line}");
            }
        }
    }
    // Along an upright track, a knob is where the filled part ends.
    s.ui_mut().page.tall = 50.0;
    s.update();
    let place = |id: &str, color| {
        let b = by_id(&s, id).iter().find(|b| b.bg_color_start == color);
        b.expect("shown").rect
    };
    let (line, up) = (place("up_2", track), place("up_2", knob));
    assert_eq!(up[1], line[1] + 45.0, "its top, half way up");
    let (line, down) = (place("up_3", track), place("up_3", knob));
    assert_eq!(
        down[1] + down[3],
        line[1] + 45.0,
        "its bottom, half way down"
    );
}

/// The labels of the slider with this heading, with the middle of each.
fn texts_of(s: &Screen<marked::UiState>, heading: &str) -> Vec<(String, f32, f32)> {
    const HEADINGS: [&str; 11] = [
        "Quiet", "Tens", "Fine", "Own", "Back", "Loose", "Hours", "Apart", "Up", "Tall", "Short",
    ];
    let all = s.labels().iter();
    let mine = all.skip_while(|t| t.text != heading).skip(2); // and its value
    let mine = mine.take_while(|t| !HEADINGS.contains(&&*t.text));
    mine.filter(|t| t.y > -1.0e6 && !t.text.is_empty())
        .map(|t| {
            let wide = t.text.chars().count() as f32 * t.size * 0.5;
            (t.text.to_string(), t.x + wide / 2.0, t.y + t.size * 0.65)
        })
        .collect()
}

/// The knobs of the slider with this id: their middles.
fn knobs_of(s: &Screen<marked::UiState>, id: &str, n: usize) -> Vec<(f32, f32)> {
    let paint = s.drawn();
    let first = by_id(s, id).as_ptr();
    let at = s.ui().boxes().iter().position(|b| std::ptr::eq(b, first));
    let all = paint[at.expect("it")..].iter();
    all.filter(|b| b.rect[2..] == [16.0, 16.0] && b.bg_color_start[3] > 0.0)
        .take(n)
        .map(|b| (b.rect[0] + 8.0, b.rect[1] + 8.0))
        .collect()
}

#[test]
fn marks_are_where_their_values_are() {
    let mut s = marked::screen();
    let said = |s: &Screen<marked::UiState>, of: &str| -> Vec<String> {
        texts_of(s, of).into_iter().map(|t| t.0).collect()
    };
    assert_eq!(said(&s, "Tens"), ["0", "20", "40", "60", "80", "100"]);
    // Without the noise of an f32.
    assert_eq!(said(&s, "Fine"), ["1", "1.2", "1.4", "1.6", "1.8", "2"]);
    assert_eq!(
        said(&s, "Own"),
        ["S", "M", "L", "2"],
        "and the bubble; 9 is too much"
    );
    assert_eq!(said(&s, "Hours"), ["0", "6", "12", "18", "24", "9", "17"]);
    let x = |s: &Screen<marked::UiState>, of: &str, text: &str| {
        texts_of(s, of)
            .iter()
            .find(|t| t.0 == text)
            .expect("shown")
            .1
    };
    // The middle of the knob, the mark and the bubble are over each other.
    for (value, at) in [(0.0, "0"), (40.0, "40"), (100.0, "100")] {
        s.ui_mut().page.plain = value;
        s.update();
        let knob = knobs_of(&s, "tens", 1)[0].0;
        assert!((knob - x(&s, "Tens", at)).abs() < 1.0, "{at}: {knob}");
    }
    let knob = knobs_of(&s, "own", 1)[0].0;
    assert!((knob - x(&s, "Own", "M")).abs() < 1.0 && (knob - x(&s, "Own", "2")).abs() < 1.0);
    // From the right.
    let back = texts_of(&s, "Back");
    assert!(back[0].0 == "0" && back[2].0 == "100" && back[0].1 > back[2].1);
    assert!((knobs_of(&s, "back", 1)[0].0 - back[2].1).abs() < 1.0);
    // Two knobs, and fewer marks when there is less.
    let knobs = knobs_of(&s, "hours", 2);
    assert!((knobs[0].0 - x(&s, "Hours", "9")).abs() < 1.0);
    assert!((knobs[1].0 - x(&s, "Hours", "17")).abs() < 1.0);
    s.ui_mut().page.most = 50.0;
    s.update();
    assert_eq!(said(&s, "Tens"), ["0", "20", "40"]);
    // An empty `label-value` hides the number at the top, not in the bubble.
    assert_eq!(said(&s, "Quiet").last().map(String::as_str), Some("18"));
    // No text is cut: `labels` gives them as they are drawn.
    assert!(
        said(&s, "Quiet").contains(&"Comfortable".to_string()),
        "{:?}",
        said(&s, "Quiet")
    );
    s.resize(320.0, 1600.0);
    s.check();
}

#[test]
fn upright_marks_and_ranges() {
    let mut s = marked::screen();
    let y = |s: &Screen<marked::UiState>, of: &str, text: &str| {
        texts_of(s, of)
            .iter()
            .find(|t| t.0 == text)
            .expect("shown")
            .2
    };
    assert!(y(&s, "Up", "S") > y(&s, "Up", "M") && y(&s, "Up", "M") > y(&s, "Up", "L"));
    let knob = knobs_of(&s, "up", 1)[0];
    let mark = y(&s, "Up", "M");
    assert!((knob.1 - mark).abs() < 1.5, "{knob:?} {mark}");
    let knobs = knobs_of(&s, "tall", 2);
    let (low, high) = (knobs[0].1, knobs[1].1);
    assert!((low - y(&s, "Tall", "9")).abs() < 1.5 && (high - y(&s, "Tall", "17")).abs() < 1.5);
    assert!(
        (low - high - 8.0 / 24.0 * 120.0).abs() < 0.1,
        "the higher one is higher"
    );

    // By pointer: the nearer knob, and with `drag-range` both.
    let hours = |s: &Screen<marked::UiState>| (s.ui().page.from, s.ui().page.to);
    let (x, top) = (knobs[0].0, high - 7.0 / 24.0 * 120.0);
    s.drag_at((x, high), (x, top + 10.0));
    assert_eq!(hours(&s), (9.0, 22.0));
    s.drag_at((x, low), (x, top + 105.0));
    assert_eq!(hours(&s), (3.0, 22.0));
    let knobs = knobs_of(&s, "short", 2);
    let middle = (knobs[0].1 + knobs[1].1) / 2.0;
    s.drag_at((knobs[0].0, middle), (knobs[0].0, middle - 5.0));
    assert_eq!(hours(&s), (5.0, 24.0), "both go up");
    // By keyboard: the knob dragged last, up is more.
    s.drag_at((x, top + 95.0), (x, top + 90.0));
    assert_eq!(hours(&s), (6.0, 24.0));
    for (key, want) in [
        (NamedKey::ArrowUp, (7.0, 24.0)),
        (NamedKey::ArrowDown, (6.0, 24.0)),
        (NamedKey::Home, (0.0, 24.0)),
        (NamedKey::Space, (0.0, 24.0)),
        (NamedKey::ArrowDown, (0.0, 23.0)),
    ] {
        s.press(key);
        assert_eq!(hours(&s), want, "{key:?}");
    }
    let out = s.read_out();
    assert!(
        out.contains("slider \"Tall\" = 23") && out.contains("the end, from 0"),
        "{out}"
    );
}

#[test]
fn a_knob_can_follow_the_pointer() {
    let mut s = marked::screen();
    let place = s.place_of("Loose").expect("shown");
    let y = place.y + place.h + 18.0;
    let x = |share: f32| 16.0 + share * 968.0; // the page's padding
    let knob = |s: &Screen<marked::UiState>| knobs_of(s, "loose", 1)[0].0 + 8.0;
    s.hold((x(0.3), y), (x(0.34), y));
    assert_eq!(s.ui().page.heat, 30.0, "the model is at a step");
    assert!(
        (knob(&s) - x(0.34)).abs() < 2.0,
        "the knob isn't: {}",
        knob(&s)
    );
    assert_eq!(s.ui().page.told, 0);
    s.let_go();
    assert!((knob(&s) - x(0.3)).abs() < 2.0, "it goes there at the end");
    assert_eq!(s.ui().page.told, 1);
    s.press(NamedKey::ArrowRight);
    assert_eq!(s.ui().page.heat, 40.0);
    assert!((knob(&s) - x(0.4)).abs() < 2.0);

    // A range, whose knobs still keep their distance.
    let place = s.place_of("Apart").expect("shown");
    let y = place.y + place.h + 18.0;
    let ends = |s: &Screen<marked::UiState>| {
        let k = knobs_of(s, "apart", 2);
        (k[0].0 - 8.0, k[1].0 + 8.0)
    };
    s.hold((x(17.0 / 24.0), y), (x(21.0 / 24.0), y));
    assert_eq!(s.ui().page.to, 20.0);
    assert!((ends(&s).1 - x(21.0 / 24.0)).abs() < 2.0, "{:?}", ends(&s));
    s.let_go();
    assert!((ends(&s).1 - x(20.0 / 24.0)).abs() < 2.0);
    s.drag_from("Apart", 0.8, 0.1);
    assert_eq!((s.ui().page.from, s.ui().page.to), (9.0, 13.0), "min-range");
}
