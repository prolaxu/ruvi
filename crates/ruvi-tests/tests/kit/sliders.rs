use ruvi::{NamedKey, View};

page!(slider, "slider");
page!(range, "range");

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
