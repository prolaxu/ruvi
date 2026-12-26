//! Every `ruvi:kit` component on a page of its own, `ui/kit/<section>/`, which
//! imports only that component (and the ones it is made to hold). A module
//! per section of the kit, a test per component.

use ruvi::testing::Screen;
use ruvi::{BoxInstance, TextLabel, View};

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

mod buttons;
mod card;
mod data;
mod display;
mod feedback;
mod inputs;
mod layout;
mod lists;
mod navigation;
mod overlays;
mod sliders;

const CLEAR: [f32; 4] = [0.0; 4];

/// The label showing `text`, as laid out.
fn label<'s, V: View>(s: &'s Screen<V>, text: &str) -> &'s TextLabel {
    let mut all = s.ui().texts().iter();
    all.find(|t| t.text == text && t.y > -1.0e6)
        .unwrap_or_else(|| panic!("no label shows {text:?}; shown: {:?}", s.texts()))
}

/// The color that is painted right under the text, as drawn now.
fn under<V: View>(s: &Screen<V>, text: &str) -> [f32; 4] {
    let t = label(s, text);
    let (x, y) = (t.x + 1.0, t.y + t.size * 0.5);
    let mut all = s.drawn().iter().rev();
    let on = |b: &&BoxInstance| b.bounds().contains(x, y) && b.bg_color_start[3] > 0.5;
    all.find(on).expect("a color").bg_color_start
}

/// The smallest box around the label showing `text`.
fn around<V: View>(s: &Screen<V>, text: &str) -> BoxInstance {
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
fn by_id<'s, V: View>(s: &'s Screen<V>, id: &str) -> &'s [BoxInstance] {
    let ids = s.ui().meta().box_ids;
    let i = ids.iter().position(|b| *b == Some(id));
    &s.ui().boxes()[i.unwrap_or_else(|| panic!("no box has id {id:?}"))..]
}

/// Whether two sizes or positions are the same, give or take rounding.
fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.6
}

#[test]
fn every_component_has_a_page() {
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let files = |dir: std::path::PathBuf| {
        let mut out = Vec::new();
        for section in std::fs::read_dir(&dir).expect("a folder").flatten() {
            if !section.path().is_dir() {
                continue;
            }
            for f in std::fs::read_dir(section.path()).expect("a section") {
                let path = f.expect("a file").path();
                out.push(path.strip_prefix(&dir).expect("inside").to_path_buf());
            }
        }
        out.sort();
        out
    };
    assert_eq!(
        files(here.join("ui/kit")),
        files(here.join("../ruvi-build/kit")),
        "a page in ui/kit/ for every component in ruvi-build/kit/"
    );
}

/// The names a `#[derive]`d struct or enum in a component file lists, as they
/// are written on a tag: `text_color` is `text-color`, `Saved` is `saved`.
fn declared(source: &str, start: &str) -> Vec<String> {
    let Some((_, body)) = source.split_once(start) else {
        return Vec::new();
    };
    let body = match body.starts_with('}') {
        true => "",
        false => body.split("\n}").next().unwrap_or(""),
    };
    let lines = body.lines().map(str::trim);
    lines
        .filter(|l| !l.is_empty() && !l.starts_with(['#', '/']))
        .map(|l| {
            let l = l.strip_prefix("pub ").unwrap_or(l);
            let l = l.strip_prefix("r#").unwrap_or(l);
            let end = l.find([':', ',', '(']).unwrap_or(l.len());
            let mut out = String::new();
            for c in l[..end].chars() {
                // `ValidationError` is `validation-error`.
                if c.is_uppercase() && !out.is_empty() {
                    out.push('-');
                }
                out.extend(c.to_lowercase());
            }
            out.replace('_', "-")
        })
        .collect()
}

/// The attributes given to every `<tag>` in `page`.
fn given(page: &str, tag: &str) -> Vec<String> {
    let mut out = Vec::new();
    for rest in page.split(&format!("<{tag}")).skip(1) {
        if !rest.starts_with([' ', '\n', '/', '>']) {
            continue; // <btn-group>, looking for <btn>
        }
        // Every other piece is a quoted value; the tag ends outside one.
        for piece in rest.split('"').step_by(2) {
            let (names, ends) = match piece.split_once('>') {
                Some((names, _)) => (names, true),
                None => (piece, false),
            };
            let names = names.split_whitespace();
            out.extend(names.map(|n| {
                let n = n.strip_prefix("v-model:").unwrap_or(n);
                n.trim_matches(['=', ':', '/']).to_string()
            }));
            if ends {
                break;
            }
        }
    }
    out
}

/// What a component takes and says is used on its page: a prop or an event
/// added to the kit needs a test.
#[test]
fn every_prop_and_event_is_used() {
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut missing = Vec::new();
    let mut seen = 0;
    for section in std::fs::read_dir(here.join("../ruvi-build/kit")).expect("the kit") {
        let section = section.expect("a section").path();
        if !section.is_dir() {
            continue;
        }
        for file in std::fs::read_dir(&section).expect("a section") {
            let file = file.expect("a component").path();
            let tag = file.file_stem().and_then(|n| n.to_str()).expect("a name");
            let page = here
                .join("ui/kit")
                .join(section.file_name().expect("a name"))
                .join(format!("{tag}.rui"));
            let source = std::fs::read_to_string(&file).expect("a component");
            let given = given(&std::fs::read_to_string(page).expect("its page"), tag);
            let props = declared(&source, "pub struct Props {").into_iter();
            let props = props.map(|p| if p == "model" { "v-model".into() } else { p });
            let events = declared(&source, "pub enum Emits {").into_iter();
            for name in props.chain(events.map(|e| format!("@{e}"))) {
                seen += 1;
                if !given.contains(&name) {
                    missing.push(format!("<{tag} {name}>"));
                }
            }
        }
    }
    assert!(seen > 150, "found only {seen} props and events");
    assert!(missing.is_empty(), "no page uses {missing:#?}");
}
