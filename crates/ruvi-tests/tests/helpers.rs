//! What stores call: links and saved settings.

use ruvi::testing::Screen;
use ruvi::NamedKey;

ruvi::include_ui!("helpers");

fn screen() -> Screen<UiState> {
    Screen::new(UiState::new())
}

#[test]
fn settings_are_there_the_next_time() {
    let mut s = screen();
    assert_eq!((&*s.ui().page.name, s.ui().page.size), ("nobody", 14.0));
    assert!(ruvi::theme::is_dark());
    s.click("Rename");
    s.click("Light");
    assert_eq!(s.ui().page.error, "");
    drop(s);
    ruvi::theme::set(ruvi::theme::Mode::Dark);
    // The app starts again.
    let s = screen();
    assert_eq!((&*s.ui().page.name, s.ui().page.size), ("Ada", 15.0));
    assert!(!ruvi::theme::is_dark());
}

#[test]
fn a_store_opens_links() {
    let mut s = screen();
    s.click("Open");
    let opened = s.opened_url();
    assert_eq!(opened.as_deref(), Some("https://ruvi.example/a%20b"));
    s.click("Open a file");
    assert_eq!(s.opened_url(), None);
    assert!(s.ui().page.error.contains("file:///etc/passwd"));
}

#[test]
fn an_href_opens_after_the_click() {
    let mut s = screen();
    s.click("Fixed");
    assert_eq!(s.opened_url().as_deref(), Some("https://fixed.example"));
    // Without a link it is a button that does something else.
    s.click("Bound");
    assert_eq!((s.ui().page.clicks, s.opened_url()), (1, None));
    s.ui_mut().page.url = "mailto:a@b.c".into();
    s.update();
    s.click("Bound");
    assert_eq!(s.ui().page.clicks, 2);
    assert_eq!(s.opened_url().as_deref(), Some("mailto:a@b.c"));
    // From data: nothing that isn't a link.
    s.ui_mut().page.url = "file:///etc/passwd".into();
    s.update();
    s.click("Bound");
    assert_eq!((s.ui().page.clicks, s.opened_url()), (3, None));
    s.ui_mut().page.url = "https://a.b".into();
    s.ui_mut().page.off = true;
    s.update();
    s.click("Bound");
    assert_eq!((s.ui().page.clicks, s.opened_url()), (3, None), "disabled");
}

#[test]
fn an_href_in_rows_with_the_keyboard_and_a_reader() {
    let mut s = screen();
    s.click("two");
    assert_eq!(s.opened_url().as_deref(), Some("https://two.example"));
    s.click("Open a file");
    s.press(NamedKey::Tab);
    s.press(NamedKey::Enter);
    assert_eq!(s.opened_url().as_deref(), Some("https://fixed.example"));
    let out = s.read_out();
    assert!(
        out.contains("link \"Fixed\"") && out.contains("link \"two\""),
        "{out}"
    );
    assert!(out.contains("button \"Open\""), "{out}");
    s.reader_press("one");
    assert_eq!(s.opened_url().as_deref(), Some("https://one.example"));
}

#[test]
fn a_template_shows_dates() {
    let mut s = screen();
    assert!(s.texts().contains(&"due "), "{:?}", s.texts());
    for (due, shown) in [
        ("2026-03-09", "due Mon, 9 Mar 2026"),
        ("2024-02-29 23:59", "due Thu, 29 Feb 2024"),
        ("soon", "due soon"),
    ] {
        s.ui_mut().page.due = due.into();
        s.update();
        assert!(s.texts().contains(&shown), "{:?}", s.texts());
    }
}

#[test]
fn what_comes_often_happens_once() {
    let mut s = screen();
    s.click("Once");
    s.wait(0.2);
    s.click("Again");
    s.wait(0.2);
    assert_eq!(s.ui().page.saves, 0, "the time starts again");
    s.wait(0.2);
    assert_eq!(s.ui().page.saves, 10, "only the last one");
    s.wait(1.0);
    assert_eq!(s.ui().page.saves, 10);
    s.click("Once");
    s.click("Stop");
    s.wait(1.0);
    assert_eq!(s.ui().page.saves, 10);
    for wait in [1.0, 4.5, 0.0, 6.0] {
        s.click("Load");
        s.wait(wait);
    }
    // At 0, not at 1, at 5.5, and not right after.
    assert_eq!(s.ui().page.loads, 2);
}

#[test]
fn a_store_changes_the_window() {
    let mut s = screen();
    s.click("Full");
    assert!(s.window().fullscreen && ruvi::is_fullscreen());
    s.click("Full");
    assert!(!s.window().fullscreen);
}

#[test]
fn a_table_is_saved_where_the_user_says() {
    let dir = std::env::temp_dir().join(format!("ruvi-export-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let to = dir.join("sites.csv");
    let mut s = screen();
    s.click("Export");
    s.settle();
    assert_eq!(s.ui().page.error, "not saved", "cancelled");
    s.choose_files([&to]);
    s.click("Export");
    s.settle();
    let text = std::fs::read_to_string(&to).unwrap();
    assert_eq!(
        text,
        "\u{feff}Name,Site\r\none,https://one.example\r\ntwo,https://two.example\r\n"
    );
    assert!(s.ui().page.error.starts_with("in "));
    s.choose_files([dir.join("not/there.csv")]);
    s.click("Export");
    s.settle();
    assert!(s.ui().page.error.starts_with("failed: "));
    std::fs::remove_dir_all(dir).unwrap();
}

/// As the docs have it.
#[derive(Default)]
struct Frame {
    size: Option<(u32, u32)>,
}

impl ruvi::App<UiState> for Frame {
    fn resize(&mut self, _: &mut UiState, w: f32, h: f32, _: &mut ruvi::Control) {
        if !ruvi::is_maximized() && !ruvi::is_fullscreen() {
            self.size = Some((w as u32, h as u32));
        }
    }
    fn close(&mut self, _: &mut UiState, _: &mut ruvi::Control) {
        if let Some(size) = self.size {
            let _ = ruvi::Saved::new("ruvi-tests").set("window", size);
        }
    }
}

#[test]
fn a_window_is_as_big_as_the_last_time() {
    let mut s = Screen::with_app(UiState::new(), Frame::default());
    s.resize(700.0, 500.0);
    s.click("Full");
    s.resize(1920.0, 1080.0);
    s.close();
    let saved = ruvi::Saved::new("ruvi-tests");
    assert_eq!(saved.get("window"), Some((700, 500)));
}
