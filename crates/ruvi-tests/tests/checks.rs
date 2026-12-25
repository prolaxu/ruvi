//! `Screen::issues` finds each kind of mistake and says where it is, and
//! nothing when there is none; and state can be saved and loaded.

use ruvi::dev::{Issue, Level, Value};
use ruvi::testing::Screen;
use ruvi::View;

ruvi::include_ui!("checks");

fn show(what: &str) -> Screen<UiState> {
    let mut s = Screen::with_size(UiState::new(), 600.0, 500.0);
    s.ui_mut().checks.show = what.into();
    s.update();
    s
}

fn kinds(all: &[Issue]) -> Vec<&'static str> {
    all.iter().map(|i| i.kind).collect()
}

/// The one issue there is.
fn only(what: &str) -> Issue {
    let mut all = show(what).issues();
    assert_eq!(all.len(), 1, "{what}: {all:#?}");
    all.remove(0)
}

#[test]
fn nothing_to_say_about_a_good_page() {
    let mut s = show("");
    assert_eq!(s.issues(), []);
    s.check();
}

#[test]
fn text_that_does_not_fit() {
    let i = only("cut");
    assert_eq!((i.kind, i.level), ("cut-off", Level::Warning));
    assert!(i.message.contains("Longer than its box"), "{i}");
    assert_eq!(i.place, "ui/checks.rui:37:55", "where it was written");
    assert_eq!(only("low").kind, "cut-off");
    let mut s = show("wide");
    s.ui_mut().checks.photo = "long ".repeat(40);
    s.update();
    assert_eq!(kinds(&s.issues()), ["off-window"]);
}

#[test]
fn text_that_can_be_scrolled_to_is_not_cut_off() {
    assert_eq!(
        show("scrolled").issues(),
        [],
        "the box is around the <scroll>"
    );
    assert_eq!(only("inner").kind, "cut-off", "this one is in it");
}

#[test]
fn text_that_can_not_be_read() {
    let dark = only("dark");
    assert_eq!((dark.kind, dark.level), ("contrast", Level::Warning));
    assert!(dark.message.contains("#11182c on #0b1020"), "{dark}");
    assert_eq!(only("dim").level, Level::Hint);
}

#[test]
fn controls_that_can_not_be_used() {
    let mut s = show("over");
    let all = s.issues();
    assert!(kinds(&all).contains(&"overlap"), "{all:#?}");
    let hints = |what| kinds(&show(what).issues());
    assert_eq!(hints("icon"), ["no-label"]);
    assert_eq!(hints("small"), ["small-target", "no-label"]);
    assert_eq!(hints("drag"), ["mouse-only"]);
    let mut s = show("");
    s.ui_mut().checks.open = true;
    s.update();
    assert_eq!(kinds(&s.issues()), ["no-way-out"]);
}

#[test]
fn state_that_is_wrong() {
    let mut s = show("nan");
    s.ui_mut().checks.rate = f32::NAN;
    s.update();
    let all = s.issues();
    assert_eq!(kinds(&all), ["nan", "nan-text"]);
    assert!(all[0].message.contains("checks.rate"), "{}", all[0]);

    let mut s = show("photo");
    assert_eq!(s.issues(), [], "none chosen yet");
    s.ui_mut().checks.photo = "/no/such/picture.png".into();
    s.update();
    assert_eq!(kinds(&s.issues()), ["image"]);

    let mut s = show("");
    let row = |n: i32| Row {
        name: format!("Row {n}"),
        done: false,
    };
    s.ui_mut().checks.rows = (0..5).map(row).collect();
    s.update();
    assert!(s.shows("2 more"), "`len` counts every item");
    let all = s.issues();
    assert_eq!(kinds(&all), ["rows"]);
    assert!(all[0].message.contains("checks.rows has 5 items"));
    assert!(all[0].place.starts_with("ui/checks.rui:"), "{}", all[0]);
}

#[test]
#[should_panic(expected = "Longer than its box")]
fn check_fails_the_test() {
    show("cut").check();
}

#[test]
fn state_comes_back_after_a_restart() {
    let mut old = UiState::new();
    old.checks.show = "é \"quoted\"\n".into();
    old.checks.count = i64::MAX;
    old.checks.rate = 0.1;
    old.checks.rows = vec![Row {
        name: "One".into(),
        done: true,
    }];
    old.checks.mode = Mode::Loud;
    old.checks.handle = Mode::Loud;
    let saved = old.dev_save().to_string();

    let mut new = UiState::new();
    new.dev_load(&Value::parse(&saved).expect("JSON"));
    let (new, old) = (&new.checks, &old.checks);
    assert_eq!(
        (&new.show, new.count, new.rate),
        (&old.show, old.count, old.rate)
    );
    assert!(new.rows == old.rows);
    assert!(
        new.mode == Mode::Quiet,
        "a type of the app's own is left out"
    );
    assert!(!saved.contains("handle"));
}

#[test]
fn state_from_an_older_version_loads_what_fits() {
    let mut s = UiState::new();
    let old =
        r#"{"checks":{"count":"text now","gone":1,"rate":2,"rows":[{"name":"A"}]},"gone":{}}"#;
    s.dev_load(&Value::parse(old).expect("JSON"));
    assert_eq!((s.checks.count, s.checks.rate), (0, 2.0));
    assert_eq!(s.checks.rows[0].name, "A");
}

/// Not only in the dev tools: a list can outgrow its rows at a user's.
#[test]
fn a_list_that_is_cut_is_printed_once() {
    let me = std::env::current_exe().expect("this program");
    let run = std::process::Command::new(me)
        .args(["--exact", "checks::a_cut_list", "--ignored", "--nocapture"])
        .output()
        .expect("started");
    let said = String::from_utf8_lossy(&run.stderr);
    assert!(run.status.success(), "{said}");
    let said: Vec<&str> = said.lines().filter(|l| l.starts_with("ruvi: ")).collect();
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains("checks.rows has 4 items but shows only the first 3"));
}

#[test]
#[ignore = "a_list_that_is_cut_is_printed_once runs it"]
fn a_cut_list() {
    let mut s = show("");
    for n in 1..8 {
        s.ui_mut().checks.rows.push(Row {
            name: format!("Row {n}"),
            done: false,
        });
        s.update();
    }
}
