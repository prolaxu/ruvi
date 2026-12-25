use super::by_id;
use ruvi::{NamedKey, View};

page!(slider, "slider");
page!(range, "range");
page!(more, "more-sliders");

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
