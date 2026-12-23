//! The tools window, fed the messages an app would send.

#![cfg(unix)]

use ruvi::dev::Value;
use ruvi::testing::Screen;
use ruvi::NamedKey;
use ruvi_cli::runner::{Message, Order};
use ruvi_cli::ui;
use std::sync::mpsc::{channel, Receiver};

type Tools = Screen<ui::UiState>;

/// The window, and the orders it gives.
fn tools() -> (Tools, Receiver<Order>) {
    let mut view = ui::UiState::new();
    let (orders, given) = channel();
    view.tools.connect(orders);
    (Screen::with_size(view, 1040.0, 760.0), given)
}

fn say(s: &mut Tools, json: &str) {
    let m = Value::parse(json).unwrap_or_else(|| panic!("not JSON: {json}"));
    s.ui_mut().tools.heard(Message::App(m));
    s.update();
}

/// The orders since the last time, as JSON.
fn told(given: &Receiver<Order>) -> Vec<String> {
    let tell = |o| match o {
        Order::Tell(m) => m.to_string(),
        o => format!("{o:?}"),
    };
    given.try_iter().map(tell).collect()
}

/// An app in a folder of its own, with one page, and its elements.
fn app(name: &str) -> (std::path::PathBuf, String) {
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(root.join("ui")).expect("a folder");
    let page = "<import src=\"ruvi:kit\" />\n<template title=\"x\">\n    <col class=\"p-4\">\n        <btn label=\"Save\" />\n    </col>\n</template>\n";
    std::fs::write(root.join("ui/app.rui"), page).expect("saved");
    let all = r#"{"is":"elements","all":[
        {"n":1,"up":0,"tag":"col","file":"ui/app.rui","line":3,"col":5,"rect":[0,0,300,200],"looks":""},
        {"n":2,"up":1,"tag":"btn","file":"ui/app.rui","line":4,"col":9,"rect":[16,16,80,40],"looks":""},
        {"n":3,"up":2,"tag":"row","file":"ruvi:kit/buttons/btn","line":37,"col":5,"rect":[16,16,80,40],"looks":"bg #8b9bff"},
        {"n":4,"up":3,"tag":"text","file":"ruvi:kit/buttons/btn","line":50,"col":9,"rect":[30,26,40,18],"text":"Save","looks":"text 14 600 #0b1020"}
    ]"#;
    (root, all.to_string())
}

#[test]
fn every_tab_is_fine() {
    let (mut s, _given) = tools();
    let (root, all) = app("tabs");
    let root = Value::from(root.to_string_lossy().into_owned());
    say(&mut s, &format!(r#"{{"is":"hello","root":{root}}}"#));
    assert!(s.shows("tabs"), "the app's name: {:?}", s.texts());
    say(&mut s, &format!("{all},\"picked\":4}}"));
    say(
        &mut s,
        r#"{"is":"state","state":{"todos":{"new":"","items":[{"title":"One","done":false}]}}}"#,
    );
    say(
        &mut s,
        r#"{"is":"event","what":"click <btn> \"Save\"","ms":20.5,"changes":["todos.new: \"a\" → \"\""],"more":2}"#,
    );
    say(
        &mut s,
        r#"{"is":"issues","issues":[{"level":"warning","kind":"contrast","message":"\"Save\" is hard to read","n":2,"place":"ui/app.rui:4:9","times":2}]}"#,
    );
    say(
        &mut s,
        r#"{"is":"request","id":1,"method":"GET","url":"https://a.test/posts?page=2","headers":["Accept: */*"],"body":""}"#,
    );
    s.ui_mut()
        .tools
        .heard(Message::Output("\u{1b}[31merror\u{1b}[0m: no".into()));
    s.update();
    for (tab, inside) in [
        ("Elements", "<btn>"),
        ("State", "todos"),
        ("Events", "click <btn> \"Save\""),
        ("Problems (1)", "\"Save\" is hard to read"),
        ("Performance", "20.5 ms at worst, 20.5 ms on average"),
        ("Network", "https://a.test/posts?page=2"),
        ("Output", "error: no"),
    ] {
        s.click(tab);
        assert!(s.shows(inside), "{tab}: {:?}", s.texts());
        s.check();
    }
}

#[test]
fn picks_an_element_and_changes_its_classes() {
    let (mut s, given) = tools();
    let (root, all) = app("classes");
    let file = root.join("ui/app.rui");
    let root = Value::from(root.to_string_lossy().into_owned());
    say(&mut s, &format!(r#"{{"is":"hello","root":{root}}}"#));
    s.click("Pick");
    assert!(told(&given).contains(&r#"{"do":"pick","on":true}"#.to_string()));
    // What was clicked is in the button, so it is the button that is picked.
    say(&mut s, &format!("{all},\"picked\":4}}"));
    assert!(
        s.shows("ui/app.rui:4:9") && s.shows("Pick"),
        "{:?}",
        s.texts()
    );
    assert!(s.shows("<btn label=\"Save\" />"), "as it was written");

    s.click("<col>");
    let outline = r#"{"do":"outline","n":1}"#.to_string();
    assert!(told(&given).contains(&outline));
    assert_eq!(s.ui().tools.classes, "p-4");
    s.click("p-4");
    s.press(NamedKey::End);
    s.type_text(" gap-nope");
    s.press(NamedKey::Enter);
    assert!(
        s.ui().tools.edit_bad,
        "it says what is wrong and saves nothing"
    );
    let read = || std::fs::read_to_string(&file).expect("the page");
    assert!(!read().contains("nope"));
    "nope".chars().for_each(|_| {
        s.press(NamedKey::Backspace);
    });
    s.type_text("2");
    s.click("Save to file");
    assert!(s.shows("Saved"), "{:?}", s.texts());
    assert!(read().contains("<col class=\"p-4 gap-2\">"), "{}", read());
}

#[test]
fn state_can_be_set() {
    let (mut s, given) = tools();
    say(
        &mut s,
        r#"{"is":"state","state":{"a":{"on":false,"n":7,"s":"x"}}}"#,
    );
    s.click("State");
    s.click("on");
    assert!(told(&given).contains(&r#"{"do":"set","path":"a.on","value":true}"#.to_string()));
    s.click("n");
    s.ui_mut().tools.value = "eight".into();
    s.click("Set");
    assert!(told(&given).is_empty() && s.shows("\"eight\" is not a number"));
    s.ui_mut().tools.value = "8".into();
    s.click("Set");
    assert_eq!(told(&given), [r#"{"do":"set","path":"a.n","value":8}"#]);
}

#[test]
fn requests_can_be_answered_here() {
    let (mut s, given) = tools();
    s.click("Network");
    say(
        &mut s,
        r#"{"is":"request","id":1,"method":"GET","url":"https://a.test/posts?page=2","headers":[],"body":""}"#,
    );
    assert!(s.shows("waiting"));
    say(
        &mut s,
        r#"{"is":"answer","id":1,"status":200,"error":"","ms":12,"size":2,"headers":["X: y"],"body":"[]","how":""}"#,
    );
    s.click("200, 12 ms");
    assert!(
        s.shows("X: y") && s.shows("Answered 200"),
        "{:?}",
        s.texts()
    );
    s.ui_mut().tools.answer_status = "500".into();
    s.click("Answer with this");
    let rule = r#"{"do":"rules","rules":[{"url":"https://a.test/posts?*","method":"GET","then":"answer","status":500,"body":"[]"}]}"#;
    assert_eq!(told(&given), [rule]);
    s.check();
    s.click("Fail");
    assert_eq!(s.ui().tools.rules.len(), 1, "one rule for an address");
    s.click("Remove");
    assert_eq!(
        told(&given).last().map(String::as_str),
        Some(r#"{"do":"rules","rules":[]}"#)
    );
}

#[test]
fn a_problem_leads_to_its_element() {
    let (mut s, _given) = tools();
    let (root, all) = app("problem");
    let root = Value::from(root.to_string_lossy().into_owned());
    say(&mut s, &format!(r#"{{"is":"hello","root":{root}}}"#));
    say(&mut s, &format!("{all}}}"));
    say(
        &mut s,
        r#"{"is":"issues","issues":[{"level":"error","kind":"rows","message":"Missing","n":2,"place":"ui/app.rui:4:9","times":1}]}"#,
    );
    s.click("Problems (1)");
    s.click("Missing");
    assert_eq!(
        (s.ui().tools.picked, s.ui().tools.tab.as_str()),
        (2, "elements")
    );
}

#[test]
fn survives_a_monkey() {
    // It finds the button that opens the editor too: not the developer's own.
    std::env::set_var("RUVI_EDITOR", "true");
    for seed in 0..3 {
        let (mut s, _given) = tools();
        let (_, all) = app("monkey");
        say(&mut s, &format!("{all}}}"));
        say(
            &mut s,
            r#"{"is":"state","state":{"a":{"on":false,"n":7,"s":"x"}}}"#,
        );
        say(
            &mut s,
            r#"{"is":"request","id":1,"method":"GET","url":"https://a.test","headers":[],"body":""}"#,
        );
        s.monkey(seed, 120);
    }
}

/// An event and the state after it, as the app sends them.
fn did(s: &mut Tools, what: &str, test: &str, n: i32) {
    let (what, test) = (Value::from(what), Value::from(test));
    say(
        s,
        &format!(
            r#"{{"is":"event","what":{what},"ms":0.5,"changes":["a.n: {} → {n}"],"more":0,"test":{test}}}"#,
            n - 1
        ),
    );
    say(
        s,
        &format!(r#"{{"is":"state","state":{{"a":{{"n":{n}}}}}}}"#),
    );
}

#[test]
fn goes_back_to_a_moment() {
    let (mut s, given) = tools();
    did(&mut s, "start", "", 1);
    did(&mut s, "click <btn> \"Add\"", "s.click(\"Add\");", 2);
    for n in 3..40 {
        did(&mut s, "timer", "", n);
    }
    s.click("Events");
    assert!(
        s.shows("37 times, 0.5 ms"),
        "timers are one entry: {:?}",
        s.texts()
    );
    told(&given);
    s.click("click <btn> \"Add\"");
    assert_eq!(
        told(&given),
        [
            r#"{"do":"freeze","on":true}"#,
            r#"{"do":"load","what":"went back","state":{"a":{"n":2}}}"#
        ]
    );
    assert!(s.shows("Back to: click <btn> \"Add\""));
    s.check();
    s.click("Go on");
    assert_eq!(told(&given), [r#"{"do":"freeze","on":false}"#]);
}

#[test]
fn what_was_done_becomes_a_test() {
    let (mut s, _given) = tools();
    let (root, _) = app("recorded");
    let _ = std::fs::remove_dir_all(root.join("tests"));
    let manifest = "[package]\nname = \"my-app\"\n";
    std::fs::write(root.join("Cargo.toml"), manifest).expect("saved");
    let at = Value::from(root.to_string_lossy().into_owned());
    say(&mut s, &format!(r#"{{"is":"hello","root":{at}}}"#));
    s.click("Events");
    s.click("Save as test");
    assert!(s.shows("Use the app first: what you do becomes the test"));
    did(&mut s, "click <input>", "s.click(\"New task\");", 1);
    did(&mut s, "key m", "s.type_text(\"m\");", 2);
    did(&mut s, "key i", "s.type_text(\"i\");", 3);
    did(&mut s, "key Enter", "s.press(NamedKey::Enter);", 4);
    did(&mut s, "timer", "", 5);
    s.click("Save as test");
    assert!(s.shows("Saved tests/recorded.rs"), "{:?}", s.texts());
    let test = std::fs::read_to_string(root.join("tests/recorded.rs")).expect("written");
    let body = "    let mut s = Screen::new(ui::UiState::new());
    s.click(\"New task\");
    // a.n: 0 → 1
    s.type_text(\"mi\");
    s.press(NamedKey::Enter);
    // a.n: 3 → 4
    s.check();
";
    assert!(test.contains(body), "{test}");
    assert!(test.contains("use my_app::ui;") && test.contains("use ruvi::NamedKey;"));
    // Another one doesn't replace it.
    s.click("Save as test");
    assert!(s.shows("Saved tests/recorded_2.rs"));
}

#[test]
fn frames_are_drawn_as_a_graph() {
    let (mut s, _given) = tools();
    s.click("Performance");
    say(
        &mut s,
        r#"{"is":"frames","count":3,"layout":2,"draw":20,"times":[[1,4],[2,20],[1,5]]}"#,
    );
    assert!(s.shows("Typical frame: 6.0 ms") && s.shows("Slowest: 22.0 ms"));
    assert!(s.shows("Over 16 ms: 1"));
    let bars = &s.ui().tools.bars;
    assert!(bars[1].late && bars[1].draw_top < bars[0].draw_top);
    s.check();
}
