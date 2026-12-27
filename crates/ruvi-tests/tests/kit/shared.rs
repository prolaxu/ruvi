//! What the tests of the kit's components share. Each component has a page of
//! its own, `ui/kit/<section>/`, which imports only that component (and the
//! ones it is made to hold).
// Not every program needs all of it.
#![allow(dead_code, unused_imports)]

pub use ruvi::testing::Screen;
pub use ruvi::{BoxInstance, TextLabel, View};

/// `page!(btn, "btn")`: the page `ui/kit/*/btn.rui` as a module, and
/// `btn::screen()` to show it. Every page is also checked for mistakes, and
/// used at random.
macro_rules! page {
    ($module:ident, $file:literal) => {
        mod $module {
            ruvi::include_ui!($file);

            #[allow(dead_code)]
            pub fn screen() -> ruvi::testing::Screen<UiState> {
                ruvi::testing::Screen::new(UiState::new())
            }

            #[test]
            fn has_no_issues() {
                screen().check();
            }

            #[test]
            fn survives_a_monkey() {
                for seed in 0..4 {
                    screen().monkey(seed, 150);
                }
            }
        }
    };
}

pub const CLEAR: [f32; 4] = [0.0; 4];

/// The label showing `text`, as laid out.
pub fn label<'s, V: View>(s: &'s Screen<V>, text: &str) -> &'s TextLabel {
    let mut all = s.ui().texts().iter();
    all.find(|t| t.text == text && t.y > -1.0e6)
        .unwrap_or_else(|| panic!("no label shows {text:?}; shown: {:?}", s.texts()))
}

/// The color that is painted right under the text, as drawn now.
pub fn under<V: View>(s: &Screen<V>, text: &str) -> [f32; 4] {
    let t = label(s, text);
    let (x, y) = (t.x + 1.0, t.y + t.size * 0.5);
    let mut all = s.drawn().iter().rev();
    let on = |b: &&BoxInstance| b.bounds().contains(x, y) && b.bg_color_start[3] > 0.5;
    all.find(on).expect("a color").bg_color_start
}

/// The smallest box around the label showing `text`.
pub fn around<V: View>(s: &Screen<V>, text: &str) -> BoxInstance {
    let t = label(s, text);
    let (x, y) = (t.x + 1.0, t.y + t.size * 0.5);
    let area = |b: &&BoxInstance| b.rect[2] * b.rect[3];
    // Of boxes the same size, the innermost, which comes last.
    let boxes = s.ui().boxes().iter().rev();
    *boxes
        .filter(|b| b.bounds().contains(x, y))
        .min_by(|a, b| area(a).total_cmp(&area(b)))
        .unwrap_or_else(|| panic!("no box around {text:?}"))
}

/// The box with this `id`, and the ones after it (what is inside it first).
pub fn by_id<'s, V: View>(s: &'s Screen<V>, id: &str) -> &'s [BoxInstance] {
    let ids = s.ui().meta().box_ids;
    let i = ids.iter().position(|b| *b == Some(id));
    &s.ui().boxes()[i.unwrap_or_else(|| panic!("no box has id {id:?}"))..]
}

/// Whether two sizes or positions are the same, give or take rounding.
pub fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.6
}
