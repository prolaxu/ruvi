//! `<route path>`, `to`, and the history of `import "ruvi:route";`.

use ruvi::testing::Screen;
use ruvi::{Key, ModifiersState, NamedKey};

mod ui {
    ruvi::include_ui!("routes");
}

const PAGES: [&str; 8] = [
    "The start",
    "A new one",
    "Order 7",
    "Order 8",
    "All orders",
    "Help",
    "Help with keys",
    "Nothing at /nowhere",
];

fn screen() -> Screen<ui::UiState> {
    Screen::with_size(ui::UiState::new(), 500.0, 900.0)
}

/// That only these pages show.
#[track_caller]
fn at(s: &Screen<ui::UiState>, path: &str, want: &[&str]) {
    assert_eq!(s.ui().route.path, path);
    let shown: Vec<&str> = PAGES.into_iter().filter(|p| s.shows(p)).collect();
    assert_eq!(shown, want, "at {path}");
}

#[test]
fn a_click_opens_a_page() {
    let mut s = screen();
    at(&s, "/", &["The start"]);
    s.click("Orders");
    at(&s, "/orders", &["All orders"]);
    assert_eq!(s.ui().page.clicks, 1, "@click runs as well");
    s.click("New");
    at(&s, "/orders/new", &["A new one"]);
    s.click("Lost");
    at(&s, "/nowhere", &["Nothing at /nowhere"]);
    s.click("Tab help");
    at(&s, "/help", &["Help"]);
    s.check();
}

#[test]
fn a_part_of_the_path_has_a_name() {
    let mut s = screen();
    s.click("Open 7");
    at(&s, "/orders/7", &["Order 7"]);
    assert!(!s.shows("The last"));
    s.click("Look");
    assert_eq!(s.ui().page.opened, "7", "an action gets it");
    s.click("Open 8");
    at(&s, "/orders/8", &["Order 8"]);
    assert!(s.shows("The last"), "a condition has it");
}

#[test]
fn back_and_forward() {
    let mut s = screen();
    s.click("Back");
    at(&s, "/", &["The start"]);
    s.click("Orders");
    s.click("Orders");
    s.click("Open 7");
    // A tab only sets the path, and that counts too.
    s.click("Tab help");
    s.click("Back");
    at(&s, "/orders/7", &["Order 7"]);
    s.click("Back");
    at(&s, "/orders", &["All orders"]);
    s.click("Back");
    at(&s, "/", &["The start"]);
    s.click("Forward");
    s.press_with(ModifiersState::ALT, Key::Named(NamedKey::ArrowRight));
    at(&s, "/orders/7", &["Order 7"]);
    s.press_with(ModifiersState::ALT, Key::Named(NamedKey::ArrowLeft));
    at(&s, "/orders", &["All orders"]);
    s.click("New");
    assert!(!s.ui().route.can_forward(), "a new way from here");
}

#[test]
fn replace_leaves_no_way_back() {
    let mut s = screen();
    s.click("Login done");
    at(&s, "/orders", &["All orders"]);
    assert!(!s.ui().route.can_back());
}

#[test]
fn a_program_can_start_anywhere() {
    let mut ui = ui::UiState::new();
    ui.route.replace("/help/keys");
    let s = Screen::with_size(ui, 500.0, 900.0);
    at(&s, "/help/keys", &["Help", "Help with keys"]);
    assert!(!s.ui().route.can_back());
}

#[test]
fn the_open_page_is_marked() {
    let mut s = screen();
    let selected = |s: &mut Screen<ui::UiState>| {
        let all = s.read_out();
        let mut marked = all.lines().filter(|l| l.contains("selected"));
        marked.any(|l| l.contains("Orders"))
    };
    assert!(!selected(&mut s) && !s.shows("In orders"));
    s.click("Open 7");
    assert!(
        selected(&mut s),
        "also for a page below it: {}",
        s.read_out()
    );
    assert!(s.shows("In orders"));
}

#[test]
fn an_empty_path_opens_nothing() {
    let mut s = screen();
    s.ui_mut().route.go("");
    s.update();
    at(&s, "/", &["The start"]);
    assert!(!s.ui().route.can_back());
}

#[test]
fn a_disabled_button_goes_nowhere() {
    let mut s = screen();
    s.ui_mut().page.locked = true;
    s.update();
    s.click("New");
    at(&s, "/", &["The start"]);
}
