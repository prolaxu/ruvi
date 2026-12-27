//! `<icons>`, a folder of `.svg` files, and `<font>`s with names of the app's.

use super::*;
use std::path::PathBuf;

/// A folder with files of this test, gone after it.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str, files: &[(&str, &str)]) -> Self {
        let dir = std::env::temp_dir().join(format!("ruvi-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for (file, text) in files {
            let path = dir.join(file);
            std::fs::create_dir_all(path.parent().expect("a folder")).expect("made");
            std::fs::write(path, text).expect("written");
        }
        Self(dir)
    }

    fn read(&self, page: &str) -> Result<Ui, Error> {
        let file = self.0.join("page.rui");
        parse::parse(page, &crate::shown(&file))
    }

    fn ui(&self, page: &str) -> Ui {
        self.read(page).unwrap_or_else(|e| panic!("{page}: {e}"))
    }

    fn fails(&self, page: &str) -> String {
        let ends = self.read(page).map(|_| ());
        ends.expect_err(page).to_string()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const BOX: &str = "<svg viewBox=\"0 0 24 24\"><rect width=\"9\" height=\"9\"/></svg>";
const DOT: &str = "<svg viewBox=\"0 0 24 24\"><circle r=\"9\"/></svg>";

fn page(style: &str, body: &str) -> String {
    format!("<style>\n{style}\n</style>\n<template title=\"T\">\n{body}\n</template>")
}

fn shown(ui: &Ui, i: usize) -> String {
    match &ui.texts[i].template[..] {
        [Segment::Lit(s)] => s.clone(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_file_is_an_icon() {
    let f = Folder::new(
        "file",
        &[
            ("icons/box-2.svg", BOX),
            ("icons/dot.SVG", DOT),
            ("icons/close.svg", DOT),
            ("icons/broken.svg", "<svg"),
            ("icons/notes.txt", "no icon"),
        ],
    );
    let ui = f.ui(&page(
        "<icons src=\"icons\" />",
        "<icon name=\"dot\"/><icon name=\"search\"/><icon name=\"box-2\"/><icon name=\"dot\"/><icon name=\"close\"/><icon name=\"times\"/>",
    ));
    let is: Vec<String> = (0..6).map(|i| shown(&ui, i)).collect();
    let built_in = |n| crate::icons::get(n).expect(n).to_string();
    assert_eq!(is[0], "\u{e000}");
    assert_eq!(is[1], built_in("search"));
    assert_eq!(
        (&*is[2], &*is[3], &*is[4]),
        ("\u{e001}", "\u{e000}", "\u{e002}")
    );
    assert_eq!(is[5], built_in("close"), "only the name is taken");
    // Only what is shown is kept, and what isn't may be broken.
    let own: Vec<char> = ui.own_icons.iter().map(|i| i.0).collect();
    assert_eq!(own, ['\u{e000}', '\u{e001}', '\u{e002}']);
    assert_eq!(ui.icons.len(), 2);
    // The folder is watched, for files that are changed or new.
    assert!(ui.files.contains(&f.0.join("icons")), "{:?}", ui.files);
}

#[test]
fn icons_go_wherever_a_name_goes() {
    let f = Folder::new(
        "names",
        &[("i/box.svg", BOX), ("i/dot.svg", DOT), ("i/close.svg", DOT)],
    );
    let style = "<icons src=\"i\" />";
    let kit = |body: &str| {
        let page = page(style, body);
        f.ui(&format!("<import src=\"ruvi:kit\" />{page}"))
    };
    let ui = kit("<btn label=\"Go\" icon=\"box\" />");
    assert_eq!(ui.own_icons.len(), 1);
    // The kit's own `close` is the app's.
    let ui = kit("<chip label=\"a\" removable />");
    assert_eq!((ui.own_icons.len(), ui.icons.len()), (1, 0));
    let ui = f.ui(&format!(
        "{SYS}{}",
        page(
            style,
            "<icon :name=\"sys.busy ? 'box' : sys.load > 1 ? 'dot' : 'check'\"/>"
        )
    ));
    assert_eq!((ui.own_icons.len(), ui.icons.len()), (2, 1));
}

#[test]
fn sets_side_by_side() {
    let f = Folder::new(
        "sets",
        &[
            ("a/home.svg", BOX),
            ("b/home.svg", DOT),
            (
                "look/theme.rui",
                "<style><icons src=\"c\" prefix=\"c-\" /></style>",
            ),
            ("look/c/home.svg", DOT),
        ],
    );
    let ui = f.ui(&format!(
        "<import src=\"look/theme.rui\" />{}",
        page(
            "<icons src=\"a\" /><icons src=\"b\" prefix=\"b-\" /><icons src=\"./look/../a\" />",
            "<icon name=\"home\"/><icon name=\"b-home\"/><icon name=\"c-home\"/>",
        )
    ));
    assert_eq!(ui.own_icons.len(), 3);
    assert_eq!(ui.own_icons[1].1, ui.own_icons[2].1);
    assert_ne!(ui.own_icons[0].1, ui.own_icons[1].1);
    let twice = f.fails(&page("<icons src=\"a\" />\n<icons src=\"b\" />", "<box/>"));
    assert!(
        twice.contains("page.rui:3:1: the icon 'home' is in"),
        "{twice}"
    );
    assert!(twice.contains("a prefix"), "{twice}");
}

#[test]
fn mistakes_in_icons() {
    let f = Folder::new(
        "mistakes",
        &[
            ("i/rocket-2.svg", BOX),
            (
                "i/words.svg",
                "<svg viewBox=\"0 0 9 9\">\n <text>A</text></svg>",
            ),
            ("i/cut.svg", "<svg viewBox"),
            ("none/readme.md", ""),
        ],
    );
    let fails = |style: &str, body: &str| f.fails(&page(style, body));
    let i = "<icons src=\"i\" />";
    let hint = fails(i, "<icon name=\"roket-2\"/>");
    assert!(
        hint.ends_with("page.rui:5:1: unknown icon 'roket-2'; did you mean 'rocket-2'?"),
        "{hint}"
    );
    let hint = fails(i, "<icon name=\"serch\"/>");
    assert!(hint.contains("did you mean 'search'?"), "{hint}");
    // At the drawing that is wrong, and what for.
    let words = fails(i, "<icon name=\"words\"/>");
    assert!(
        words.contains("words.svg:2:2: an icon can't have <text>"),
        "{words}"
    );
    assert!(words.ends_with("(for the icon 'words')"), "{words}");
    let bound = fails(i, "<icon :name=\"is_dark() ? 'words' : 'search'\"/>");
    assert_eq!(bound, words);
    assert!(fails(i, "<icon name=\"cut\"/>").contains("cut.svg:1:"));
    for (style, wanted) in [
        ("<icons src=\"no\" />", "cannot read the folder"),
        ("<icons src=\"none\" />", "no .svg file in"),
        ("<icons />", "src"),
        ("<icons src=\"i\" name=\"a\" />", "name"),
    ] {
        let said = fails(style, "<box/>");
        assert!(
            said.contains("page.rui:2:1: ") && said.contains(wanted),
            "{said}"
        );
    }
}

/// Fonts that are in the repository.
const FONTS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../site/live/fonts");

fn font(name: &str, file: &str) -> String {
    format!("<font name=\"{name}\" src=\"{FONTS}/{file}\" />")
}

#[test]
fn a_font_has_any_name() {
    let style = [
        font("title", "Inter-Bold.ttf"),
        font("title", "Inter-SemiBold.ttf"),
        font("unused", "Inter-Regular.ttf"),
        font("body-2", "Inter-Regular.ttf"),
        font("mono", "JetBrainsMono-Regular.ttf"),
        "<class name=\"big\" apply=\"text-xl font-title font-bold\" />".into(),
    ]
    .concat();
    let ui = ui(&page(
        &style,
        "<text class=\"font-body-2 italic\">a</text><text class=\"big\">b</text><text font=\"title\">c</text><text class=\"font-mono font-bold\">d</text><text class=\"big\" font=\"sans\">e</text><icon name=\"check\" class=\"font-title\"/>",
    ));
    let weights: Vec<u32> = ui.texts.iter().map(|t| t.weight).collect();
    assert_eq!(
        weights,
        [32_000 + 2400, 64_000 + 700, 64_000 + 400, 1700, 700, 0]
    );
    // Those that a text has, and as many files as each has.
    let mut fonts: Vec<(&str, u32)> = ui.fonts.iter().map(|f| (&*f.name, f.adds)).collect();
    fonts.sort_unstable();
    assert_eq!(
        fonts,
        [
            ("body-2", 32_000),
            ("mono", 1000),
            ("title", 64_000),
            ("title", 64_000)
        ]
    );
}

#[test]
fn a_font_is_no_color() {
    let kit = "<import src=\"ruvi:kit\" />";
    let page = page(&font("primary", "Inter-Bold.ttf"), "<btn label=\"a\" />");
    ui(&format!("{kit}{page}"));
}

#[test]
fn mistakes_in_font_names() {
    let title = font("title", "Inter-Bold.ttf");
    let (said, line) = fail(&page(&title, "<text class=\"font-titel\">a</text>"));
    for wanted in [
        "'font-titel': there is no font 'titel'",
        "sans, mono, title",
        "semibold, bold",
        "did you mean 'font-title'?",
    ] {
        assert!(said.contains(wanted), "{said}");
    }
    assert_eq!(line, 5);
    let (said, _) = fail(&page("", "<text font=\"title\">a</text>"));
    assert!(
        said.contains("the fonts are sans, mono, and <font name=\"title\""),
        "{said}"
    );
    let (said, _) = fail(&page(
        &format!("{title}<class name=\"a\" apply=\"font-tite\" />"),
        "<box/>",
    ));
    assert!(said.contains("'font-title'"), "{said}");
    for (name, wanted) in [
        ("bold", "can't be called 'bold'"),
        ("normal", "how bold"),
        ("2nd", "starts with a letter"),
        ("a b", "starts with a letter"),
    ] {
        let (said, _) = fail(&page(&font(name, "Inter-Bold.ttf"), "<box/>"));
        assert!(said.contains(wanted), "{said}");
    }
}
