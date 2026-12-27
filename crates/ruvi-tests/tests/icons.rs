//! Icons of the app's own from `.svg` files, and fonts with names of its own.

use ruvi::testing::Screen;
use ruvi::theme::{self, Mode};
use ruvi::{TextLabel, View, NAMED};

mod ui {
    ruvi::include_ui!("icons");
}

type Page = Screen<ui::UiState>;

fn page() -> Page {
    Screen::with_size(ui::UiState::new(), 1400.0, 640.0)
}

fn label<'a>(s: &'a Page, text: &str) -> &'a TextLabel {
    let mut all = s.labels().iter();
    all.find(|t| t.text == text).expect(text)
}

/// The icon that is shown last before `text`, as in a button.
fn icon_before(s: &Page, text: &str) -> String {
    let before = s.labels().iter().take_while(|t| t.text != text);
    let icon = before
        .filter(|t| t.weight == 0 && !t.text.is_empty())
        .last();
    icon.expect("an icon").text.to_string()
}

fn own(icon: &str) -> bool {
    icon.starts_with(|c| ('\u{e000}'..'\u{f000}').contains(&c))
}

#[test]
fn drawings_are_icons_everywhere() {
    let mut s = page();
    // In a kit component, given as a prop.
    assert!(!own(&icon_before(&s, "Built in")));
    assert!(own(&icon_before(&s, "Launch")) && own(&icon_before(&s, "Tile")));
    assert_ne!(icon_before(&s, "Launch"), icon_before(&s, "Tile"));
    // Bound to state: another one after a click.
    let before = icon_before(&s, "Closes");
    s.reader_press("More");
    assert!(s.ui().page.on);
    let after = icon_before(&s, "Closes");
    assert!(own(&before) && own(&after) && before != after);
}

#[test]
fn the_kits_icons_can_be_replaced() {
    let mut s = page();
    let at = s.labels().iter().position(|t| t.text == "Closes").unwrap();
    let close = s.labels()[at + 1].clone();
    assert!(close.weight == 0 && own(&close.text), "{close:?}");
    s.click(&close.text);
    assert_eq!(s.ui().page.shut, 1);
}

#[test]
fn only_what_is_used_is_in_the_program() {
    let s = page();
    let icons = s.ui().meta().theme.icons;
    // Some 25 drawings and built-in icons, where all built-in ones are 160 KB.
    assert!(icons.len() < 14_000, "{} bytes", icons.len());
    let fonts = s.ui().meta().theme.fonts;
    let mut names: Vec<_> = fonts.iter().map(|f| (f.name, f.adds)).collect();
    names.sort_unstable();
    assert_eq!(
        names.len(),
        3,
        "the one that nothing uses is left out: {names:?}"
    );
}

#[test]
fn texts_have_the_fonts_they_name() {
    let s = page();
    let title = label(&s, "A title of its own").weight;
    assert_eq!((title >= NAMED, title % NAMED), (true, 400));
    let spaced = label(&s, "Spaced").weight;
    assert_eq!(spaced / NAMED, title / NAMED);
    assert_eq!(spaced % NAMED % 4000, 700);
    let (code, bold) = (label(&s, "let own = 1;"), label(&s, "let bold = 2;"));
    assert_eq!(code.weight + 300, bold.weight);
    assert_ne!(code.weight / NAMED, title / NAMED);
}

/// `RUVI_SHOTS=folder` keeps the pictures, to look at.
#[test]
fn it_can_be_drawn() {
    let kept = std::env::var_os("RUVI_SHOTS").map(std::path::PathBuf::from);
    let dir = kept.clone().unwrap_or_else(std::env::temp_dir);
    let mut s = page();
    for mode in [Mode::Dark, Mode::Light] {
        theme::set(mode);
        s.update();
        let file = dir.join(format!("ruvi-icons-{mode:?}.png"));
        match s.screenshot(&ui::WINDOW, &file) {
            Err(ruvi::Error::NoAdapter) => return,
            r => r.expect("drawn"),
        }
        if kept.is_none() {
            let _ = std::fs::remove_file(&file);
        }
    }
}
