//! Virtual lists whose rows differ in height.

use ruvi::testing::Screen;
use ruvi::NamedKey;

mod ui {
    ruvi::include_ui!("uneven");
}

const ROWS: usize = 5000;

fn post(n: usize) -> ui::Post {
    ui::Post {
        n: n as i32,
        text: "some words that go on ".repeat(1 + n * 7 % 11),
        open: false,
    }
}

fn page() -> Screen<ui::UiState> {
    let mut s = Screen::with_size(ui::UiState::new(), 500.0, 600.0);
    s.ui_mut().page.posts = (0..ROWS).map(post).collect();
    s.update();
    s
}

/// The rows on screen: their number, top and height.
fn rows(s: &Screen<ui::UiState>) -> Vec<(usize, f32, f32)> {
    let mut out: Vec<(usize, f32, f32)> = Vec::new();
    for t in s.texts() {
        let Some(n) = t.strip_prefix("post ") else {
            continue;
        };
        let at = s.place_of(t).unwrap();
        out.push((n.parse().unwrap(), at.y, 0.0));
    }
    out.sort_by_key(|r| r.0);
    for i in 1..out.len() {
        out[i - 1].2 = out[i].1 - out[i - 1].1;
    }
    out
}

/// One after another, without gaps in the numbers, and all over the window.
fn whole(s: &Screen<ui::UiState>) {
    let rows = rows(s);
    assert!(rows.len() > 2, "{rows:?}");
    for w in rows.windows(2) {
        assert_eq!(w[0].0 + 1, w[1].0, "{rows:?}");
        assert!(w[0].2 > 30.0, "{rows:?}");
    }
    let (first, last) = (rows[0], rows[rows.len() - 1]);
    assert!(first.1 < 60.0 || first.0 == 0, "{rows:?}");
    assert!(last.1 > 300.0 || last.0 == ROWS - 1, "{rows:?}");
}

#[test]
fn rows_are_as_tall_as_what_is_in_them() {
    let s = page();
    whole(&s);
    let rows = rows(&s);
    assert!(rows[1].2 > rows[0].2 + 10.0, "{rows:?}");
}

#[test]
fn scrolling_is_steady_both_ways() {
    let mut s = page();
    s.point_at(100.0, 300.0);
    for dy in [700.0, 700.0, 90.0, -400.0, 5000.0, -3000.0, -600.0, -37.0] {
        let before = rows(&s);
        s.wheel(dy);
        s.settle();
        whole(&s);
        // What was on screen and still is has moved by just that much.
        let after = rows(&s);
        let on_screen = |y: f32| (0.0..600.0).contains(&y);
        for (n, y, _) in before.iter().filter(|r| on_screen(r.1)) {
            if let Some(now) = after.iter().find(|r| r.0 == *n && on_screen(r.1)) {
                let by = y - now.1;
                assert!((by - dy).abs() < 1.0, "{n} moved by {by}, not {dy}");
            }
        }
    }
}

#[test]
fn from_one_end_to_the_other() {
    let mut s = page();
    s.point_at(100.0, 300.0);
    s.press(NamedKey::End);
    s.settle();
    whole(&s);
    let last = *rows(&s).last().unwrap();
    assert_eq!(last.0, ROWS - 1);
    s.press(NamedKey::PageUp);
    s.settle();
    whole(&s);
    s.press(NamedKey::Home);
    s.settle();
    whole(&s);
    assert_eq!(rows(&s)[0].0, 0);
    assert!(rows(&s)[0].1 >= 0.0);
}

#[test]
fn a_row_that_grows_pushes_those_below() {
    let mut s = page();
    let before = rows(&s);
    s.click("post 1");
    assert!(s.shows("more on 1"));
    let after = rows(&s);
    assert_eq!(before[1].1, after[1].1);
    assert!((after[1].2 - before[1].2 - 94.0).abs() < 1.0, "{after:?}");
    whole(&s);
}

#[test]
fn rows_come_and_go() {
    let mut s = page();
    s.point_at(100.0, 300.0);
    s.wheel(4000.0);
    s.settle();
    s.ui_mut().page.posts.truncate(5);
    s.update();
    s.settle();
    assert!(s.shows("post 4"), "{:?}", s.texts());
    s.ui_mut().page.posts.clear();
    s.update();
    assert!(rows(&s).is_empty());
    s.ui_mut().page.posts = (0..ROWS).map(post).collect();
    s.update();
    whole(&s);
    // In a narrower window they wrap more.
    let was = rows(&s)[1].2;
    s.resize(300.0, 600.0);
    s.settle();
    whole(&s);
    assert!(rows(&s)[1].2 > was);
}

#[test]
fn it_holds_against_random_use() {
    page().monkey(3, 300);
}

#[test]
fn holds_up_under_stress() {
    crate::stress::stress(page, |ui, n| {
        crate::stress::shuffle(&mut ui.page.posts, n, post)
    });
}
