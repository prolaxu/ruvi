//! Dark and light mode, and colors set while the app runs.

use ruvi::testing::Screen;
use ruvi::theme::{self, Mode};
use ruvi::Color;

mod ui {
    ruvi::include_ui!("theme");
}

type Page = Screen<ui::UiState>;

const BLACK: Color = [0.0, 0.0, 0.0, 1.0];
const WHITE: Color = [1.0; 4];
const RED: Color = [1.0, 0.0, 0.0, 1.0];
const GREEN: Color = [0.0, 1.0, 0.0, 1.0];
const BLUE: Color = [0.0, 0.0, 1.0, 1.0];
const YELLOW: Color = [1.0, 1.0, 0.0, 1.0];

fn page() -> Page {
    Screen::with_size(ui::UiState::new(), 600.0, 900.0)
}

/// The box with this width.
fn wide(s: &Page, width: f32) -> ruvi::BoxInstance {
    let mut all = s.drawn().iter();
    *all.find(|b| b.rect[2] == width && b.rect[3] > 0.0)
        .unwrap_or_else(|| panic!("no box is {width} wide"))
}

fn bg(s: &Page, width: f32) -> Color {
    wide(s, width).bg_color_start
}

fn text(s: &Page, text: &str) -> Color {
    s.labels()
        .iter()
        .find(|t| t.text == text)
        .expect(text)
        .color
}

#[track_caller]
fn same(is: Color, wanted: Color) {
    let near = is.iter().zip(wanted).all(|(a, b)| (a - b).abs() < 0.003);
    assert!(near, "{is:?} is not {wanted:?}");
}

fn half(c: Color) -> Color {
    [c[0], c[1], c[2], 0.5]
}

#[test]
fn dark_until_told_otherwise() {
    let s = page();
    assert!(s.shows("mode dark") && s.shows("night") && !s.shows("only by day"));
    assert_eq!(bg(&s, 101.0), ui::colors::BRAND, "as the app compares it");
    same(bg(&s, 101.0), BLUE);
    same(bg(&s, 110.0), WHITE);
    same(wide(&s, 110.0).border_color, RED);
    same(bg(&s, 109.0), BLUE);
    assert_eq!(wide(&s, 109.0).border_color[3], 0.0);
}

#[test]
fn everything_follows_the_mode() {
    let mut s = page();
    s.click("light");
    assert!(s.shows("mode light") && s.shows("day") && s.shows("only by day"));
    same(bg(&s, 101.0), GREEN);
    same(bg(&s, 102.0), half(GREEN));
    let sky = wide(&s, 103.0);
    same(sky.bg_color_start, WHITE);
    same(sky.bg_color_end, GREEN);
    let lines = wide(&s, 104.0);
    same(lines.border_color, BLACK);
    same(lines.shadow_color, half(BLACK));
    same(bg(&s, 105.0), GREEN);
    same(bg(&s, 106.0), [0.5, 0.5, 0.5, 1.0]);
    same(bg(&s, 107.0), GREEN);
    let fixed = ruvi::color::hex("#123456");
    same(bg(&s, 108.0), fixed);
    same(bg(&s, 109.0), fixed);
    same(wide(&s, 109.0).border_color, BLACK);
    same(bg(&s, 110.0), RED);
    assert_eq!(wide(&s, 110.0).border_color[3], 0.0);
    same(bg(&s, 111.0), half(GREEN));
    same(bg(&s, 112.0), GREEN);
    same(bg(&s, 113.0), GREEN);
    same(text(&s, "own"), GREEN);
    same(text(&s, "fixed"), RED);
    same(text(&s, "mode light"), ruvi::color::hex("#0f172a"));
    assert!(s.shows("code #00ff00"), "{:?}", s.texts());

    s.click("switch");
    same(bg(&s, 105.0), BLACK);
    same(bg(&s, 107.0), RED);
    s.hover("switch");
    same(bg(&s, 96.0), GREEN);

    s.click("dark");
    s.leave();
    same(bg(&s, 105.0), WHITE);
    same(bg(&s, 101.0), BLUE);
    assert!(s.shows("code #0000ff"));
}

#[test]
fn a_brand_color_of_the_users() {
    let mut s = page();
    s.click("paint");
    assert!(s.shows("painted"));
    for w in [101.0, 112.0, 113.0] {
        same(bg(&s, w), YELLOW);
    }
    same(bg(&s, 102.0), half(YELLOW));
    same(text(&s, "on brand"), BLACK);
    s.click("light");
    same(bg(&s, 101.0), YELLOW);
    s.click("typo");
    assert!(s.shows("there is no color token 'brnd'; did you mean 'brand'?"));
    s.click("unpaint");
    same(bg(&s, 101.0), GREEN);
    s.click("dark");
    same(bg(&s, 101.0), BLUE);
    same(text(&s, "on brand"), WHITE);
}

#[test]
fn from_outside_of_an_action() {
    let mut s = page();
    theme::set(Mode::Light);
    s.update();
    assert_eq!((theme::mode(), theme::is_dark()), (Mode::Light, false));
    same(bg(&s, 101.0), GREEN);
    same(theme::color("brand").unwrap(), GREEN);
    theme::set_color("link", theme::color("ink").unwrap()).unwrap();
    s.update();
    same(bg(&s, 102.0), half(BLACK));
    same(bg(&s, 101.0), GREEN);
    // Another token's color, which goes on following it.
    theme::reset_colors();
    theme::set_color("brand", RED).unwrap();
    s.update();
    same(bg(&s, 102.0), half(RED));
    assert!(theme::reset_color("nothing").is_err());
}

#[test]
fn a_test_leaves_nothing_for_the_next() {
    for _ in 0..2 {
        let mut s = page();
        same(bg(&s, 101.0), BLUE);
        s.click("light");
        s.click("paint");
    }
    assert_eq!(theme::mode(), Mode::Dark);
}

#[test]
fn all_modes_at_all_widths() {
    for width in [320.0, 390.0, 1000.0] {
        let mut s = Screen::with_size(ui::UiState::new(), width, 1200.0);
        for m in ["light", "auto", "dark"] {
            s.click(m);
            assert!(s.shows(&format!("mode {m}")));
        }
    }
}
