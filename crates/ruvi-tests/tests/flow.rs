//! Order, room and windows of all shapes: `ui/flow.rui`.

use crate::{close, place, places};
use ruvi::testing::Screen;

mod ui {
    ruvi::include_ui!("flow");
}

fn at(width: f32, height: f32) -> Screen<ui::UiState> {
    Screen::with_size(ui::UiState::new(), width, height)
}

#[test]
fn from_the_other_end() {
    let s = at(800.0, 600.0);
    let (a1, a2) = (place(&s, "a1"), place(&s, "a2"));
    assert_eq!((a1[0], a2[0]), (760.0, 672.0), "from the right");
    let a3: Vec<f32> = places(&s, "a3").iter().map(|r| r[0]).collect();
    assert_eq!(a3, [760.0, 712.0, 664.0]);
    let (b1, b2) = (place(&s, "b1"), place(&s, "b2"));
    assert_eq!(b1[1], b2[1] + 48.0, "from the bottom up");
}

#[test]
fn in_another_order() {
    let s = at(800.0, 600.0);
    let x = ["c4", "c3", "c1", "c2"].map(|c| place(&s, c)[0]);
    assert_eq!(x, [0.0, 48.0, 96.0, 144.0]);
}

#[test]
fn auto_margins_take_the_room() {
    let s = at(800.0, 600.0);
    let x = |id: &str| place(&s, id)[0];
    assert_eq!([x("d1"), x("d2"), x("d3")], [0.0, 712.0, 760.0]);
    assert_eq!(x("e1"), 380.0);
    let (f1, f2) = (place(&s, "f1"), place(&s, "f2"));
    assert_eq!((f2[0], f2[1] - f1[1]), (760.0, 140.0));
    let (f3, f4) = (place(&s, "f3"), place(&s, "f4"));
    assert_eq!(f3[1], f4[1]);
    assert_eq!(f3[1], f1[1] + 160.0 + 30.0);
    assert_eq!(
        (f3[0], f4[0]),
        (0.0, 400.0),
        "in the middle of what is left"
    );
}

#[test]
fn letters_stand_on_one_line() {
    let s = at(800.0, 600.0);
    let (big, small) = (s.place_of("Big").unwrap(), s.place_of("small").unwrap());
    // Lower than in the middle, higher than at the end.
    assert!(small.y > big.y && small.y + small.h < big.y + big.h);
}

#[test]
fn shrink_gives_way() {
    let s = at(800.0, 600.0);
    let (h1, h2) = (place(&s, "h1"), place(&s, "h2"));
    assert_eq!((h1[2], h2[0], h2[2]), (720.0, 720.0, 80.0));
    assert_eq!(place(&at(1200.0, 600.0), "h1")[2], 1000.0);
}

#[test]
fn windows_below_a_width_and_turned() {
    let shown = |s: &Screen<ui::UiState>, id: &str| !places(s, id).is_empty();
    let (narrow, wide) = (at(767.0, 900.0), at(768.0, 600.0));
    assert!(!shown(&narrow, "i1") && shown(&wide, "i1"));
    assert!(shown(&narrow, "i2") && !shown(&wide, "i2"));
    let w = |s: &Screen<ui::UiState>, id: &str| place(s, id)[2];
    assert_eq!((w(&narrow, "i3"), w(&wide, "i3")), (767.0, 80.0));
    assert_eq!(w(&at(1024.0, 600.0), "i3"), 1024.0, "from md to lg only");
    assert_eq!((w(&narrow, "i4"), w(&wide, "i4")), (80.0, 40.0));
    assert_eq!((w(&narrow, "i5"), w(&at(699.0, 600.0), "i5")), (40.0, 80.0));
    let i6 = |x, y| w(&at(x, y), "i6");
    assert_eq!([i6(500.0, 900.0), i6(700.0, 600.0)], [28.0, 20.0]);
    assert_eq!([i6(800.0, 600.0), i6(800.0, 900.0)], [40.0, 20.0]);
    assert!(close(place(&narrow, "i7")[0], 8.0) && close(place(&wide, "i7")[0], 24.0));
    // Turned while it is open.
    let mut s = at(800.0, 600.0);
    s.resize(800.0, 900.0);
    assert_eq!(w(&s, "i4"), 80.0);
}

#[test]
fn it_has_no_issues() {
    at(800.0, 600.0).check();
}
