//! Grids at every width: `ui/cells.rui`.

use crate::{close, place, places};
use ruvi::testing::Screen;

mod ui {
    ruvi::include_ui!("cells");
}

fn at(width: f32) -> Screen<ui::UiState> {
    Screen::with_size(ui::UiState::new(), width, 1000.0)
}

/// How wide `n` of `of` columns are in `all`, with `gap` between them.
fn cols(n: f32, of: f32, all: f32, gap: f32) -> f32 {
    (all - gap * (of - 1.0)) / of * n + gap * (n - 1.0)
}

#[test]
fn twelve_columns_add_up_at_every_width() {
    for width in (320..1500).step_by(37) {
        let s = at(width as f32);
        let all = place(&s, "g12");
        let wide = |n: f32| cols(n, 12.0, all[2], 12.0);
        let (a1, a2) = (place(&s, "a1"), place(&s, "a2"));
        let (n1, n2) = match width {
            0..640 => (12.0, 12.0),
            640..1024 => (6.0, 6.0),
            _ => (3.0, 9.0),
        };
        assert!(close(a1[2], wide(n1)) && close(a2[2], wide(n2)), "{width}");
        // Both end where the grid does.
        let end = all[0] + all[2];
        assert!(close(a2[0] + a2[2], end), "{width}: {a2:?} {all:?}");
        assert_eq!(a1[1] == a2[1], n1 < 12.0, "beside each other at {width}");
        let (a3, a4) = (place(&s, "a3"), place(&s, "a4"));
        assert!(close(a4[0] + a4[2], end) && a3[1] == a4[1]);
        assert!(close(a4[0], all[0] + wide(8.0) + 12.0), "from the ninth");
        let (a5, a6) = (place(&s, "a5"), place(&s, "a6"));
        assert!(close(a5[0], all[0] + wide(2.0) + 12.0), "two left free");
        assert!(close(a6[0], a5[0] + a5[2] + 12.0 + wide(1.0) + 12.0));
        assert!(close(a6[0] + a6[2], end));
    }
}

#[test]
fn columns_have_widths_of_their_own() {
    for width in [360.0, 800.0, 1200.0] {
        let s = at(width);
        let all = place(&s, "own");
        let [b1, b2, b3, b4, b5] = ["b1", "b2", "b3", "b4", "b5"].map(|b| place(&s, b));
        assert_eq!(b1[2], 200.0);
        assert!(close(b4[2], all[2] * 0.1), "{b4:?}");
        assert!(close(b3[2], b2[2] * 2.0), "{b2:?} {b3:?}");
        assert!(close(b4[0] + b4[2], (all[0] + all[2]).max(b4[0] + b4[2])));
        assert!(close(b5[2], b1[2] + 10.0 + b2[2]), "over the first two");
        assert!(b5[1] > b1[1]);
    }
    // As wide as the longest text in it, and the rest.
    let s = at(800.0);
    let (all, c1, c2) = (place(&s, "auto"), place(&s, "c1"), place(&s, "c2"));
    assert_eq!((c1[0], c1[2]), (c2[0], c2[2]));
    assert!(close(c1[0] + c1[2], all[0] + all[2]));
    let long = s.place_of("A longer name").expect("shows");
    assert!(close(c1[0], long.x + long.w + 8.0), "{c1:?} {long:?}");
}

#[test]
fn a_cell_takes_several_rows() {
    let s = at(800.0);
    let [d1, d2, d3, d4, d5] = ["d1", "d2", "d3", "d4", "d5"].map(|d| place(&s, d));
    assert_eq!(d1[3], 40.0 * 2.0 + 8.0, "both rows and the gap");
    assert!(d2[1] == d3[1] && d3[0] > d2[0]);
    assert!(
        d4[1] == 48.0 + d2[1] && d4[0] == d2[0],
        "beside it, not under"
    );
    assert!(d5[0] == d1[0] && d5[1] == d4[1] + 48.0);
    assert!(close(d4[0] + d4[2], d3[0] + d3[2]));
}

#[test]
fn as_many_columns_as_fit() {
    for (width, in_line) in [(320.0, 1), (560.0, 2), (800.0, 3), (1400.0, 5)] {
        let s = at(width);
        let e = places(&s, "e");
        assert_eq!(e.len(), 5);
        let first = e.iter().filter(|r| r[1] == e[0][1]).count();
        assert_eq!(first, in_line, "at {width}");
        assert!(e.iter().all(|r| r[2] >= 240.0));
    }
}

#[test]
fn a_list_goes_on_where_the_others_end() {
    let s = at(800.0);
    let (f0, f, f9) = (place(&s, "f0"), places(&s, "f"), place(&s, "f9"));
    assert!(f[0][1] == f0[1] && f[2][1] == f0[1] && f[3][1] > f0[1]);
    assert!(f9[1] == f[4][1] && f9[0] > f[4][0]);
}

#[test]
fn order_moves_cells() {
    let s = at(700.0);
    let [h1, h2, h3] = ["h1", "h2", "h3"].map(|h| place(&s, h));
    assert!(h3[0] < h2[0] && h2[0] < h1[0], "{h1:?} {h2:?} {h3:?}");
    let s = at(800.0);
    let [h1, h2, h3] = ["h1", "h2", "h3"].map(|h| place(&s, h));
    assert!(h2[0] < h3[0] && h3[0] < h1[0]);
}

#[test]
fn it_has_no_issues() {
    for width in [320.0, 800.0, 1200.0] {
        at(width).check();
    }
}
