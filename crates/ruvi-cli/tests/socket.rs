//! A real app process on the socket: it says how it is, does what it is told,
//! and its next run goes on where it was.

use ruvi::dev::Value;
use ruvi_cli::rows;
use ruvi_cli::socket::{Line, Socket};
use std::io::Write;
use std::process::{Child, Command};
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant};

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
    start_at(socket.address())
}

fn start_at(address: &str) -> Child {
    let me = std::env::current_exe().expect("this program");
    Command::new(me)
        .args(["--exact", "app"])
        .env("RUVI_DEV", address)
        .env("RUVI_DEV_HEADLESS", "1")
        .stdout(std::process::Stdio::null())
        .spawn()
        .expect("started")
}

/// The next message that is a `what`.
#[track_caller]
fn next(from: &Receiver<Value>, what: &str) -> Value {
    loop {
        let Ok(m) = from.recv_timeout(Duration::from_secs(20)) else {
            panic!("no {what} came");
        };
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

/// A socket, its line, and what comes in.
fn listen() -> (Socket, Line, Receiver<Value>) {
    let line = Line::default();
    let (say, heard) = channel();
    let socket = Socket::open(line.clone(), move |m| {
        let _ = say.send(m);
    });
    (socket.expect("a socket"), line, heard)
}

fn tell<const N: usize>(line: &Line, what: &str, more: [(&str, Value); N]) {
    let mut m = vec![("do".to_string(), what.into())];
    m.extend(more.map(|(k, v)| (k.to_string(), v)));
    line.send(&Value::Map(m));
}

fn ends(app: &mut Child, what: &str) {
    let end = Instant::now() + Duration::from_secs(10);
    while app.try_wait().expect("known").is_none() {
        assert!(Instant::now() < end, "{what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn clicks_are_told_with_what_they_changed() {
    let (socket, line, heard) = listen();
    let mut app = start(&socket);
    next(&heard, "issues");
    tell(&line, "click", [("text", "Save".into())]);
    let event = next(&heard, "event");
    assert_eq!(event.text("what"), "click <btn> \"Save\"");
    assert_eq!(event.text("test"), "s.click(\"Save\");");
    assert!(event.num("n") > 0.0, "the element");
    // The frame after it says why it was drawn.
    let frames = next(&heard, "frames");
    let times = frames.get("times").expect("times").items();
    let cause = times[0].items().get(2).and_then(Value::as_str);
    assert_eq!(cause, Some("click <btn> \"Save\""), "{frames}");
    assert_eq!(frames.get("size").expect("a size").items().len(), 2);

    tell(&line, "elements", []);
    let all = next(&heard, "elements");
    let all = all.get("all").expect("all").items();
    let col = all.iter().find(|e| e.text("tag") == "col").expect("there");
    let layout = col.get("layout").expect("its layout");
    assert_eq!(layout.get("padding"), Some(&vec![16.0; 4].into()));
    assert_eq!(layout.text("flow"), "column");

    // Asked again, it has nothing new to say.
    tell(&line, "elements", []);
    tell(&line, "size", [("w", 500.into())]);
    loop {
        let m = heard
            .recv_timeout(Duration::from_secs(20))
            .expect("the new size");
        assert_ne!(m.text("is"), "elements", "the same again");
        if m.get("size") == Some(&vec![500.0, 400.0].into()) {
            break;
        }
    }

    // What is outlined is drawn, and gone when that is over.
    let marks = || next(&heard, "frames").num("marks");
    let first = |tag: &str| {
        all.iter()
            .find(|e| e.text("tag") == tag)
            .expect("there")
            .num("n")
    };
    tell(&line, "outline", [("n", first("btn").into())]);
    assert!(marks() > 0.0);
    tell(&line, "peek", [("n", first("col").into())]);
    assert!(marks() >= 4.0, "its padding too");
    tell(&line, "peek", [("n", 0.into())]);
    marks();
    tell(&line, "outline", [("n", 0.into())]);
    assert_eq!(marks(), 0.0);
    tell(&line, "outlines", [("on", true.into())]);
    assert!(marks() > 0.0, "every box");
    tell(&line, "outlines", [("on", false.into())]);
    assert_eq!(marks(), 0.0);
    tell(&line, "changes", [("on", true.into())]);
    marks();
    tell(&line, "click", [("text", "Save".into())]);
    assert!(marks() > 0.0, "the number changed");
    assert_eq!(marks(), 0.0, "and the marks go");

    // The next click picks.
    tell(&line, "pick", [("on", true.into())]);
    tell(&line, "click", [("text", "Save".into())]);
    assert!(next(&heard, "elements").num("picked") > 0.0);
    drop(line);
    app.kill().and_then(|()| app.wait()).expect("ended");
}

#[test]
fn an_app_does_not_mind_what_it_is_told() {
    let (socket, line, heard) = listen();
    let mut app = start(&socket);
    next(&heard, "state");
    let odd: Value = vec![1.0, 2.0].into();
    line.send(&Value::Null);
    line.send(&odd);
    tell(&line, "nothing it knows", []);
    tell(&line, "set", []);
    tell(
        &line,
        "set",
        [("path", "sample.nope.3".into()), ("value", 1.into())],
    );
    tell(
        &line,
        "set",
        [("path", "sample.count".into()), ("value", "five".into())],
    );
    tell(
        &line,
        "set",
        [("path", "sample".into()), ("value", odd.clone())],
    );
    tell(&line, "load", [("state", odd.clone()), ("place", odd)]);
    tell(&line, "outline", [("n", 1.0e18.into())]);
    tell(&line, "peek", [("n", (-3).into())]);
    tell(&line, "size", [("w", (-1.0).into()), ("h", 1.0e30.into())]);
    tell(&line, "speed", [("to", (-1).into())]);
    tell(&line, "outlines", [("on", true.into())]);
    tell(&line, "click", [("text", "no such text".into())]);
    tell(&line, "check", []);
    next(&heard, "checked");
    app.kill().and_then(|()| app.wait()).expect("ended");
}

#[test]
fn an_app_goes_when_the_tools_go_first() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a port");
    let port = listener.local_addr().expect("a port").port();
    let mut app = start_at(&format!("tcp:{port}:secret"));
    let (tools, _) = listener.accept().expect("it came");
    let mut said = String::new();
    let mut from = std::io::BufReader::new(tools);
    while !said.contains("hello") {
        std::io::BufRead::read_line(&mut from, &mut said).expect("a line");
    }
    assert!(said.starts_with("secret\n"), "that goes first: {said}");
    // One without a window has nothing left to do; with one it goes on.
    drop(from);
    ends(&mut app, "it noticed");
}

#[test]
fn an_app_that_crashes_leaves_its_state() {
    let (socket, line, heard) = listen();
    let mut app = start(&socket);
    next(&heard, "state");
    tell(
        &line,
        "set",
        [("path", "sample.count".into()), ("value", 9.into())],
    );
    next(&heard, "state");
    app.kill().and_then(|()| app.wait()).expect("ended");
    // Said to nobody: no error, no waiting.
    let began = Instant::now();
    for _ in 0..1000 {
        tell(&line, "elements", []);
    }
    line.hang_up();
    assert!(line.has_state() && began.elapsed() < Duration::from_secs(2));
}

/// Connects as an app would, and says `bytes`.
#[cfg(unix)]
fn say(socket: &Socket, bytes: &[u8]) -> impl Write {
    let mut to = std::os::unix::net::UnixStream::connect(socket.address()).expect("connected");
    to.write_all(bytes).expect("said");
    to
}

#[cfg(unix)]
#[test]
fn half_messages_and_nonsense_are_left_out() {
    let (socket, _line, heard) = listen();
    let app = say(
        &socket,
        b"\xff\xfe\n{\"is\":\n\n{\"is\":\"a\"}\nnull\n{\"is\":\"b\"}\n{\"is\":\"c",
    );
    assert_eq!(next(&heard, "a").text("is"), "a");
    next(&heard, "b");
    drop(app);
    let rest = heard.recv_timeout(Duration::from_millis(200));
    assert!(rest.is_err(), "half of one isn't one: {rest:?}");
}

#[cfg(unix)]
#[test]
fn only_the_newest_app_counts() {
    let (socket, line, heard) = listen();
    let mut old = say(&socket, b"{\"is\":\"state\",\"state\":{\"a\":1}}\n");
    next(&heard, "state");
    let _new = say(&socket, b"{\"is\":\"hello\"}\n");
    next(&heard, "hello");
    let _ = old.write_all(b"{\"is\":\"state\",\"state\":{}}\n");
    assert!(heard.recv_timeout(Duration::from_millis(200)).is_err());
    assert!(line.has_state());
}

#[cfg(unix)]
#[test]
fn an_app_that_does_not_listen_holds_up_nobody() {
    let (socket, line, heard) = listen();
    // As one that is stopped in a debugger: it is connected and never reads.
    let _app = say(&socket, b"{\"is\":\"hello\"}\n");
    next(&heard, "hello");
    let began = Instant::now();
    let long = "x".repeat(100_000);
    for _ in 0..100 {
        tell(&line, "set", [("value", long.as_str().into())]);
    }
    assert!(
        began.elapsed() < Duration::from_secs(2),
        "{:?}",
        began.elapsed()
    );
}

#[test]
fn what_is_switched_on_stays_on_for_the_next_run() {
    let (socket, line, heard) = listen();
    tell(&line, "size", [("w", 400.into())]);
    tell(&line, "speed", [("to", 0.5.into())]);
    tell(&line, "speed", [("to", 0.2.into())]);
    let (mut from, mut to) = ruvi::dev::dial(socket.address()).expect("connected");
    to.write_all(b"{\"is\":\"hello\"}\n").expect("said");
    next(&heard, "hello");
    tell(&line, "last", []);
    let mut got = Vec::new();
    ruvi::dev::read(&mut from, |m| {
        got.push(m.to_string());
        m.text("do") != "last"
    });
    assert_eq!(got, [r#"{"do":"speed","to":0.2}"#, r#"{"do":"last"}"#]);
}

/// As on Windows, which has no sockets that are files.
#[test]
fn a_port_lets_only_those_in_that_know_the_secret() {
    let line = Line::default();
    let (say, heard) = channel();
    let socket = Socket::port(line.clone(), move |m| {
        let _ = say.send(m);
    });
    let socket = socket.expect("a port");
    let mut app = start(&socket);
    next(&heard, "state");
    tell(
        &line,
        "set",
        [("path", "sample.count".into()), ("value", 5.into())],
    );
    assert_eq!(count(&next(&heard, "state")), 5.0);

    let (address, _) = socket.address().rsplit_once(':').expect("a secret");
    for wrong in ["", "0", &"0".repeat(32), &"0".repeat(5000)] {
        let (mut from, mut to) = ruvi::dev::dial(&format!("{address}:{wrong}")).expect("a port");
        let _ = to.write_all(b"{\"is\":\"hello\"}\n");
        let mut rest = Vec::new();
        let _ = std::io::Read::read_to_end(&mut from, &mut rest);
        assert!(rest.is_empty(), "it hangs up");
    }
    tell(
        &line,
        "set",
        [("path", "sample.count".into()), ("value", 6.into())],
    );
    assert_eq!(
        count(&next(&heard, "state")),
        6.0,
        "the app is still the one"
    );
    app.kill().and_then(|()| app.wait()).expect("ended");
}
