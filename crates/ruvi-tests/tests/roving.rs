//! Arrow keys between the items of `role="tablist"`, `radiogroup` and
//! `toolbar`.

use ruvi::testing::Screen;
use ruvi::NamedKey::{self, *};

mod ui {
    ruvi::include_ui!("roving");
}

fn page() -> Screen<ui::UiState> {
    let mut s = Screen::new(ui::UiState::new());
    s.ui_mut().page.rows = ["a", "b"].map(|name| ui::Row { name: name.into() }).into();
    s.update();
    s
}

/// What has the focus after `keys`.
fn after(s: &mut Screen<ui::UiState>, keys: &[NamedKey]) -> String {
    for &k in keys {
        assert!(s.press(k), "{k:?} went to the app");
    }
    s.press(Enter);
    s.ui().page.at.clone()
}

#[test]
fn arrows_go_from_tab_to_tab() {
    let mut s = page();
    assert_eq!(after(&mut s, &[Tab, ArrowRight]), "two");
    assert_eq!(after(&mut s, &[ArrowRight, ArrowRight]), "one", "around");
    assert_eq!(after(&mut s, &[ArrowLeft]), "three");
    assert_eq!(after(&mut s, &[Home]), "one");
    assert_eq!(after(&mut s, &[End]), "three");
    s.ui_mut().page.off = true;
    s.update();
    assert_eq!(after(&mut s, &[ArrowLeft]), "one", "not to one that is off");
}

#[test]
fn up_and_down_where_items_are_above_each_other() {
    let mut s = page();
    assert_eq!(after(&mut s, &[Tab, Tab, Tab, Tab, ArrowDown]), "down");
    assert_eq!(after(&mut s, &[ArrowUp]), "up");
    assert!(!s.press(ArrowRight), "not used");
}

#[test]
fn each_row_of_a_list_is_a_group_of_its_own() {
    let mut s = page();
    let to_first = [Tab, Tab, Tab, Tab, Tab, Tab];
    assert_eq!(after(&mut s, &to_first), "cut 0");
    assert_eq!(after(&mut s, &[End]), "paste 0");
    assert_eq!(after(&mut s, &[ArrowRight]), "cut 0");
}

#[test]
fn elsewhere_the_app_gets_the_arrows() {
    let mut s = page();
    assert!(!s.press(ArrowRight), "no focus");
    s.click("One");
    assert!(
        !s.press(ArrowRight),
        "clicked, not gone to with the keyboard"
    );
    s.click("After");
    s.press(Tab);
    s.press_with(ruvi::ModifiersState::SHIFT, ruvi::Key::Named(Tab));
    assert!(!s.press(ArrowRight));
}
