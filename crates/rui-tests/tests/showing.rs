//! `v-if` and `v-for`: what was hidden can be shown again.

use rui::testing::Screen;

mod ui {
    rui::include_ui!("showing");
}

#[test]
fn hidden_labels_come_back() {
    let mut s = Screen::new(ui::UiState::new());
    assert_eq!(s.texts(), ["Off"]);
    for on in [true, false, true] {
        s.ui_mut().page.on = on;
        s.update();
        assert_eq!(s.texts(), [if on { "On" } else { "Off" }]);
    }
}

#[test]
fn list_rows_come_and_go() {
    let mut s = Screen::new(ui::UiState::new());
    for names in [&["a", "b"][..], &["a"], &["a", "b", "c"], &[]] {
        s.ui_mut().page.names = names
            .iter()
            .map(|n| ui::Name {
                text: n.to_string(),
            })
            .collect();
        s.update();
        assert_eq!(s.texts()[1..], *names);
    }
}
