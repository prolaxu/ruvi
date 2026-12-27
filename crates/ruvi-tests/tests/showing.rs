//! `v-if` and `v-for`: what was hidden can be shown again.

use ruvi::testing::Screen;

mod ui {
    ruvi::include_ui!("showing");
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

#[test]
fn hidden_rows_take_no_gap() {
    let mut s = Screen::new(ui::UiState::new());
    let marks = |on: &[bool]| {
        let each = "abcde".chars().zip(on);
        each.map(|(c, on)| ui::Mark {
            text: c.to_string(),
            on: *on,
        })
        .collect()
    };
    let mut places = |on: &[bool]| {
        s.ui_mut().page.marks = marks(on);
        s.update();
        ["a", "/a", "-a", "e", "/e", "-e"].map(|t| s.place_of(t).map(|r| (r.x, r.y)))
    };
    let far = places(&[true, true, false, false, true]);
    let near = places(&[true, false, false, false, true]);
    assert_eq!(far[..3], near[..3], "the first stays");
    assert!(near[3] < far[3] && near[5].unwrap().1 < far[5].unwrap().1);
    // Two shown of five are where two of two are.
    s.ui_mut().page.marks = marks(&[true, true]);
    s.update();
    let two = ["b", "/b", "-b"].map(|t| s.place_of(t).map(|r| (r.x, r.y)));
    assert_eq!(near[3..], two);
}

#[test]
fn v_show_hides_rows_too() {
    let mut s = Screen::new(ui::UiState::new());
    let mark = |text: &str, on| ui::Mark {
        text: text.into(),
        on,
    };
    s.ui_mut().page.marks = vec![mark("a", true), mark("b", false), mark("c", true)];
    s.update();
    assert!(!s.shows("+a") && !s.shows("=a"));
    s.ui_mut().page.on = true;
    s.update();
    for (text, on) in [("a", true), ("b", false), ("c", true)] {
        assert_eq!(s.shows(&format!("+{text}")), on, "v-show");
        assert_eq!(s.shows(&format!("={text}")), on, "v-if and v-show");
    }
}
