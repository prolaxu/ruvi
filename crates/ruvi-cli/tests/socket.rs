//! A real app process on the socket: it says how it is, does what it is told,
//! and its next run goes on where it was.

#![cfg(unix)]

use ruvi::dev::Value;
use ruvi_cli::rows;
use ruvi_cli::socket::{Line, Socket};
use std::process::{Child, Command};
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

mod sample {
    ruvi::include_ui!("sample");
}

/// Not a test of its own: this program is started again, with a socket, to
/// be the app.
#[test]
fn app() {
    if std::env::var_os("RUVI_DEV").is_some() {
        ruvi::launch(sample::WINDOW, sample::UiState::new(), ()).expect("it ran");
    }
}

fn start(socket: &Socket) -> Child {
    let me = std::env::current_exe().expect("this program");
    Command::new(me)
        .args(["--exact", "app"])
        .env("RUVI_DEV", socket.path())
        .env("RUVI_DEV_HEADLESS", "1")
        .stdout(std::process::Stdio::null())
        .spawn()
        .expect("started")
}

/// The next message that is a `what`.
fn next(from: &Receiver<Value>, what: &str) -> Value {
    loop {
        let m = from.recv_timeout(Duration::from_secs(20));
        let m = m.unwrap_or_else(|_| panic!("no {what} came"));
        if m.text("is") == what {
            return m;
        }
    }
}

fn count(state: &Value) -> f64 {
    let sample = state.get("state").and_then(|s| s.get("sample"));
    sample.expect("the store").num("count")
}

#[test]
fn talks_to_an_app_and_to_the_next_one() {
    let line = Line::default();
    let (say, heard) = channel();
    let socket = Socket::open(line.clone(), move |m| {
        let _ = say.send(m);
    });
    let socket = socket.expect("a socket");
    let mut first = start(&socket);
    assert_eq!(next(&heard, "hello").text("source"), "tests/ui/sample.rui");
    assert_eq!(count(&next(&heard, "state")), 1.0);

    let set = |path: &str, to: Value| {
        line.send(&Value::map([
            ("do", "set".into()),
            ("path", path.into()),
            ("value", to),
        ]));
    };
    set("sample.count", 41.into());
    let event = next(&heard, "event");
    assert_eq!(
        event.get("changes").expect("changes").items(),
        ["sample.count: 1 → 41".into()]
    );
    assert_eq!(count(&next(&heard, "state")), 41.0);

    line.send(&Value::map([("do", "elements".into())]));
    let all = rows::elements(next(&heard, "elements").get("all").expect("all"));
    let find = |tag: &str| all.iter().find(|e| e.tag == tag).expect("there");
    let btn = find("btn");
    assert_eq!((btn.file.as_str(), btn.line), ("tests/ui/sample.rui", 13));
    assert!(btn.shown() && !btn.built_in());
    assert!(all.iter().any(|e| e.text == "41"), "as it is now");

    line.send(&Value::map([("do", "check".into())]));
    let checked = next(&heard, "checked");
    let kinds = checked.get("issues").expect("issues").items().iter();
    let bad: Vec<_> = kinds.filter(|i| i.text("level") != "hint").collect();
    assert_eq!(bad.len(), 1, "{bad:?}");
    assert_eq!(bad[0].text("kind"), "cut-off");

    first.kill().and_then(|()| first.wait()).expect("ended");
    let mut second = start(&socket);
    next(&heard, "hello");
    assert_eq!(count(&next(&heard, "state")), 1.0, "it starts anew");
    assert_eq!(
        count(&next(&heard, "state")),
        41.0,
        "and gets its state back"
    );
    second.kill().and_then(|()| second.wait()).expect("ended");
}
