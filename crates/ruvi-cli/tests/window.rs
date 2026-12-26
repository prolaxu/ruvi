//! The tools window, fed the messages an app would send.

use ruvi::dev::Value;
use ruvi::testing::Screen;
use ruvi::{Key, ModifiersState, NamedKey};
use ruvi_cli::faults::Fault;
use ruvi_cli::pointer::Pointer;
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
        s.resize(480.0, 360.0);
        assert!(s.shows(inside), "{tab}, small: {:?}", s.texts());
        s.check();
        s.resize(1040.0, 760.0);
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
    assert!(told(&given).is_empty(), "looking changes nothing");
    s.click("Go back here");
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

fn key(s: &mut Tools, with: ModifiersState, c: &str) {
    s.press_with(with, Key::Character(c.into()));
}

#[test]
fn the_tree_folds_and_moves_with_the_keys() {
    let (mut s, given) = tools();
    let (root, all) = app("keys");
    let root = Value::from(root.to_string_lossy().into_owned());
    say(&mut s, &format!(r#"{{"is":"hello","root":{root}}}"#));
    say(&mut s, &format!("{all}}}"));
    assert!(
        s.shows("label=\"Save\""),
        "what it is given: {:?}",
        s.texts()
    );
    told(&given);
    s.press(NamedKey::ArrowDown);
    s.press(NamedKey::ArrowDown);
    assert_eq!(s.ui().tools.tag, "<btn>");
    let outlined = [r#"{"do":"outline","n":1}"#, r#"{"do":"outline","n":2}"#];
    assert_eq!(told(&given), outlined);
    s.press(NamedKey::ArrowLeft);
    assert_eq!(s.ui().tools.tag, "<col>", "to the one it is in");
    s.press(NamedKey::ArrowLeft);
    assert_eq!(s.ui().tools.elements.len(), 1, "closed");
    s.press(NamedKey::ArrowRight);
    assert_eq!(s.ui().tools.elements.len(), 2);
    key(&mut s, ModifiersState::CONTROL, "f");
    s.type_text("btn");
    assert_eq!(s.ui().tools.elements.len(), 1, "found");
    key(&mut s, ModifiersState::CONTROL, "2");
    assert_eq!(s.ui().tools.tab, "state");
}

#[test]
fn the_pointer_marks_elements_in_the_app() {
    let mut view = ui::UiState::new();
    let (orders, given) = channel();
    view.tools.connect(orders);
    let (_, all) = app("pointer");
    let all = Value::parse(&format!("{all}}}")).expect("JSON");
    view.tools.heard(Message::App(all));
    let mut s = Screen::with_app(view, Pointer);
    told(&given);
    s.hover("<btn>");
    assert_eq!(told(&given), [r#"{"do":"peek","n":2}"#]);
    s.leave();
    assert_eq!(told(&given), [r#"{"do":"peek","n":0}"#]);
    s.type_text("?");
    assert!(s.shows("Open it in the editor"), "{:?}", s.texts());
    s.check();
    s.press(NamedKey::Escape);
    assert!(!s.shows("Open it in the editor"));
}

#[test]
fn says_how_an_element_is_laid_out() {
    let (mut s, _given) = tools();
    let (root, _) = app("layout");
    let root = Value::from(root.to_string_lossy().into_owned());
    say(&mut s, &format!(r#"{{"is":"hello","root":{root}}}"#));
    say(&mut s, r#"{"is":"state","state":{"a":{"b":7}}}"#);
    say(
        &mut s,
        r##"{"is":"elements","all":[{"n":1,"up":0,"tag":"col","file":"ui/app.rui","line":3,"col":5,"rect":[0,0,300,200],
            "looks":"bg #0b1020  ·  radius 8","layout":{"flow":"column","margin":[1,2,3,4],"padding":[16,17,18,19],"gap":[8,8],
            "justify":"start","align":"center","width":"fill","height":"fit","limits":""}}]}"##,
    );
    s.click("<col>");
    for text in [
        "300 x 200 at 0, 0",
        "17",
        "column",
        "center",
        "8",
        "background",
        "#0b1020",
    ] {
        assert!(s.shows(text), "{text}: {:?}", s.texts());
    }
    s.check();
}

#[test]
fn a_build_that_fails_is_shown_everywhere() {
    let (mut s, _given) = tools();
    let (root, _) = app("fault");
    let fault = Fault {
        error: true,
        message: "unknown element <bnt>".into(),
        file: "ui/app.rui".into(),
        path: root.join("ui/app.rui"),
        line: 4,
        col: 9,
        ..Fault::default()
    };
    s.ui_mut().tools.heard(Message::Faults(vec![fault]));
    s.ui_mut().tools.heard(Message::Problem("not built".into()));
    s.update();
    s.check();
    s.click("ui/app.rui:4:9: unknown element <bnt>");
    assert_eq!(s.ui().tools.tab, "problems");
    assert!(s.shows("Problems (1)") && s.shows("        <btn label=\"Save\" />"));
    s.check();
    s.resize(480.0, 360.0);
    s.check();
    s.ui_mut().tools.copy_fault(0);
    s.update();
    let copied = s.clipboard().unwrap_or_default().to_string();
    assert!(
        copied.starts_with("error: unknown element <bnt>\n  at ui/app.rui:4:9\n"),
        "{copied}"
    );
    s.ui_mut().tools.heard(Message::Faults(Vec::new()));
    s.ui_mut().tools.heard(Message::Status("Running".into()));
    s.update();
    assert!(s.shows("No problems on this page"), "{:?}", s.texts());
}

#[test]
fn the_app_can_be_shown_another_way() {
    let (mut s, given) = tools();
    let mut choose = |what: &str| {
        s.ui_mut().tools.view = true;
        s.update();
        s.check();
        s.click(what);
        told(&given)
    };
    assert_eq!(
        choose("Outline every element"),
        [r#"{"do":"outlines","on":true}"#]
    );
    assert_eq!(
        choose("Outline every element"),
        [r#"{"do":"outlines","on":false}"#]
    );
    assert_eq!(
        choose("Mark what changes"),
        [r#"{"do":"changes","on":true}"#]
    );
    assert_eq!(choose("Slow motion"), [r#"{"do":"speed","to":0.2}"#]);
    assert_eq!(choose("Light mode"), [r#"{"do":"mode","to":"light"}"#]);
    assert_eq!(choose("Dark mode"), [r#"{"do":"mode","to":"dark"}"#]);
    assert_eq!(choose("Dark mode"), [r#"{"do":"mode","to":""}"#], "its own");
    assert_eq!(choose("375, a phone"), [r#"{"do":"size","w":375}"#]);
}

#[test]
fn lists_and_groups_can_be_changed() {
    let (mut s, given) = tools();
    say(
        &mut s,
        r#"{"is":"state","state":{"a":{"items":[{"t":"x"},{"t":"y"}],"none":null}}}"#,
    );
    s.click("State");
    let path = |s: &Tools, p: &str| s.ui().tools.fields.iter().position(|f| f.path == p);
    let pick = |s: &mut Tools, p: &str| {
        let i = path(s, p).unwrap_or_else(|| panic!("no {p}"));
        s.ui_mut().tools.pick_field(i);
        s.update();
        s.check();
    };
    pick(&mut s, "a.items");
    s.click("Add an item");
    let set = |v: &str| format!(r#"{{"do":"set","path":"a.items","value":{v}}}"#);
    assert_eq!(told(&given), [set(r#"[{"t":"x"},{"t":"y"},{}]"#)]);
    s.click("Edit as JSON");
    assert!(s.ui().tools.json.contains("\"t\": \"x\""));
    s.ui_mut().tools.json = "[".into();
    s.click("Set");
    assert!(s.shows("this is not JSON") && told(&given).is_empty());
    s.ui_mut().tools.json = "[]".into();
    s.click("Set");
    assert_eq!(told(&given), [set("[]")]);
    s.click("Copy as JSON");
    assert!(s.clipboard().is_some_and(|c| c.starts_with("[\n  {")));
    pick(&mut s, "a.items");
    pick(&mut s, "a.items.0");
    s.click("Duplicate");
    assert_eq!(told(&given), [set(r#"[{"t":"x"},{"t":"x"},{"t":"y"}]"#)]);
    s.click("Remove");
    assert_eq!(told(&given), [set(r#"[{"t":"y"}]"#)]);
}

#[test]
fn events_can_be_found_and_say_what_they_changed() {
    let (mut s, _given) = tools();
    did(&mut s, "click <btn> \"Add\"", "", 2);
    did(&mut s, "timer", "", 3);
    s.click("Events");
    s.click("a.n: 1 → 2");
    let changes = &s.ui().tools.event_changes;
    let changes: Vec<&str> = changes.iter().map(|c| c.text.as_str()).collect();
    assert_eq!(changes, ["a.n", "1", "2"]);
    s.check();
    s.reader_press("Leave out timers");
    assert_eq!(s.ui().tools.events.len(), 1);
    s.reader_press("Leave out timers");
    s.click("Find an event or a change");
    s.type_text("2 → 3");
    assert_eq!(s.ui().tools.events.len(), 1);
    assert_eq!(s.ui().tools.events[0].name, "timer");
}

#[test]
fn says_why_frames_were_drawn() {
    let (mut s, _given) = tools();
    s.click("Performance");
    say(
        &mut s,
        r#"{"is":"frames","layout":2,"draw":20,"times":[[1,4,"click <btn>"],[2,20,"timer"],[1,5,"timer"],[1,1,""]],
            "size":[700,400],"boxes":[12,40],"texts":[3,9],"memory":104857600}"#,
    );
    for text in [
        "2 frames",
        "an animation",
        "12 shown, room for 40",
        "100 MB",
        "700 × 400",
    ] {
        assert!(s.shows(text), "{text}: {:?}", s.texts());
    }
    s.ui_mut().tools.look_at_frame(1.5 / 240.0);
    s.update();
    assert!(s.shows("layout 2.0 ms, drawing 20.0 ms, for: timer"));
    s.check();
}

#[test]
fn output_can_be_searched_and_follows() {
    let (mut s, _given) = tools();
    s.click("Output");
    for n in 0..300 {
        let line = if n == 7 {
            "warning: seven".into()
        } else {
            format!("line {n}")
        };
        s.ui_mut().tools.heard(Message::Output(line));
    }
    s.update();
    assert!(s.shows("line 299"), "at the end: {:?}", s.texts());
    s.check();
    s.click("Warnings");
    assert_eq!(s.ui().tools.output.len(), 1);
    s.click("All");
    s.click("Find a line");
    s.type_text("line 29");
    assert_eq!(s.ui().tools.output.len(), 11);
}

#[test]
fn what_an_app_says_cannot_break_it() {
    let (mut s, _given) = tools();
    for m in [
        r#"{}"#,
        r#"[1]"#,
        r#"{"is":"hello"}"#,
        r#"{"is":"elements"}"#,
        r#"{"is":"elements","all":[{"n":99,"up":99},{"n":-1,"up":3}],"picked":99}"#,
        r#"{"is":"state","state":[1,2]}"#,
        r#"{"is":"event"}"#,
        r#"{"is":"frames","times":[[],[1],[1,2,3,4],7],"size":[1]}"#,
        r#"{"is":"issues","issues":7}"#,
        r#"{"is":"answer","id":5}"#,
        r#"{"is":"request"}"#,
    ] {
        say(&mut s, m);
        for n in 1..=7 {
            s.ui_mut().tools.open_nth(n);
            s.update();
        }
    }
    // A state like that of an app with a lot in it.
    let big: Vec<String> = (0..20_000)
        .map(|n| format!(r#"{{"n":{n},"t":"x"}}"#))
        .collect();
    let big = big.join(",");
    s.ui_mut().tools.open("state");
    let began = std::time::Instant::now();
    say(
        &mut s,
        &format!(r#"{{"is":"state","state":{{"a":{{"all":[{big}]}}}}}}"#),
    );
    assert!(s.shows("20000 items"));
    assert!(began.elapsed().as_secs() < 5, "{:?}", began.elapsed());
}
