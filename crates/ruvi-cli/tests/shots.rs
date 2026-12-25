//! Pictures of the tools window with a real app behind it, to look at after a
//! change to its pages:
//!
//! ```sh
//! RUVI_SHOTS=/tmp/shots RUVI_DEV_HEADLESS=1 cargo test -p ruvi-cli --test shots -- --ignored
//! ```
//!
//! `RUVI_SHOTS_APP=gallery` takes another app than the counter.

use ruvi::dev::Value;
use ruvi::testing::Screen;
use ruvi_cli::faults::Fault;
use ruvi_cli::runner::{Message, Order, Runner};
use ruvi_cli::ui;
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant};

type Tools = Screen<ui::UiState>;

/// Passes on what the app says until it says a `what`, and a little longer.
fn until(s: &mut Tools, heard: &Receiver<Message>, what: &str) {
    let end = Instant::now() + Duration::from_secs(300);
    let mut found = false;
    loop {
        let wait = match found {
            true => Duration::from_millis(500),
            false => end.saturating_duration_since(Instant::now()),
        };
        let Ok(m) = heard.recv_timeout(wait) else {
            assert!(found, "no {what} came");
            return s.update();
        };
        found |= matches!(&m, Message::App(m) if m.text("is") == what);
        s.ui_mut().tools.heard(m);
    }
}

#[test]
#[ignore = "takes pictures; see the top of the file"]
fn pictures() {
    let dir = std::path::PathBuf::from(std::env::var_os("RUVI_SHOTS").expect("RUVI_SHOTS"));
    std::fs::create_dir_all(&dir).expect("a folder");
    let app = std::env::var("RUVI_SHOTS_APP").unwrap_or("counter".into());
    let (say, heard) = channel();
    let (orders, inbox) = channel();
    let args = ["-p", &app, "--offline"].map(String::from).to_vec();
    let runner = Runner::new(args, true, move |m| say.send(m).is_ok()).expect("a socket");
    let running = std::thread::spawn(move || runner.run(inbox));

    let mut view = ui::UiState::new();
    view.tools.connect(orders.clone());
    let mut s = Screen::with_size(view, 1040.0, 760.0);
    until(&mut s, &heard, "elements");
    if app == "counter" {
        for n in [1, 2, 7] {
            let set = [
                ("do", "set".into()),
                ("path", "counter.count".into()),
                ("value", n.into()),
            ];
            orders
                .send(Order::Tell(Value::map(set)))
                .expect("it listens");
            until(&mut s, &heard, "state");
        }
    }
    let sizes = [(1040.0, 760.0), (480.0, 640.0)];
    // The app itself, with an element pointed at, and with all outlined.
    let picture = |s: &mut Tools, name: &str, what: [(&str, Value); 2]| {
        let [(what, more), (key, to)] = what;
        let file = dir.join(format!("{app}-{name}.png"));
        let file = Value::from(file.to_string_lossy().into_owned());
        for m in [
            Value::map([("do", what.into()), (key, more)]),
            Value::map([("do", "picture".into()), ("to", file)]),
            Value::map([("do", what.into()), (key, to)]),
        ] {
            orders.send(Order::Tell(m)).expect("it listens");
        }
        until(s, &heard, "pictured");
    };
    let named = |s: &Tools, tag: &str| {
        let row = s.ui().tools.elements.iter().find(|e| e.name == tag);
        row.map_or(1, |e| e.id)
    };
    let box_ = named(&s, "<box>");
    picture(
        &mut s,
        "app-pointed-at",
        [("peek", box_.into()), ("n", 0.into())],
    );
    picture(
        &mut s,
        "app-outlined",
        [("outlines", true.into()), ("on", false.into())],
    );
    // As if some of it had been clicked.
    s.ui_mut().tools.pick_row(3);
    until(&mut s, &heard, "frames");
    s.ui_mut().tools.pick_event(0);
    s.ui_mut().tools.pick_field(1);
    s.ui_mut().tools.look_at_frame(0.01);
    for tab in [
        "elements",
        "state",
        "events",
        "problems",
        "performance",
        "network",
        "output",
    ] {
        s.ui_mut().tools.open(tab);
        for (w, h) in sizes {
            s.resize(w, h);
            s.update();
            let file = dir.join(format!("{app}-{tab}-{w}.png"));
            s.screenshot(&ui::WINDOW, &file).expect("a picture");
        }
    }
    // What a mistake looks like, in its tab and in the others.
    let fault = Fault {
        error: true,
        message: "unknown element <pannel>; did you mean <panel>?".into(),
        file: "ui/app.rui".into(),
        path: s.ui().tools.app_file("ui/app.rui"),
        line: 12,
        col: 9,
        ..Fault::default()
    };
    s.ui_mut().tools.heard(Message::Faults(vec![fault]));
    s.ui_mut().tools.heard(Message::Problem(
        "not built; fix the errors and save".into(),
    ));
    for (tab, (w, h)) in [("problems", sizes[0]), ("elements", sizes[1])] {
        s.ui_mut().tools.open(tab);
        s.resize(w, h);
        let file = dir.join(format!("{app}-mistake-{tab}.png"));
        s.screenshot(&ui::WINDOW, &file).expect("a picture");
    }
    let _ = orders.send(Order::Stop);
    running.join().expect("it stopped");
}
