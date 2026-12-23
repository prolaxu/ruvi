//! `ruvi dev` on a real app: the counter is built and run again, and goes on
//! counting where it was.

#![cfg(unix)]

use ruvi::dev::Value;
use ruvi_cli::runner::{Message, Order, Runner};
use std::process::Command;
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

/// Runs the test below in a process of its own, whose apps have no window.
#[test]
fn the_state_is_kept() {
    let me = std::env::current_exe().expect("this program");
    let run = Command::new(me)
        .args(["--exact", "a_run", "--ignored", "--nocapture"])
        .env("RUVI_DEV_HEADLESS", "1")
        .output()
        .expect("started");
    let printed = String::from_utf8_lossy(&run.stdout) + String::from_utf8_lossy(&run.stderr);
    assert!(run.status.success(), "{printed}");
}

/// The count in the next message with the state.
fn count(from: &Receiver<Message>) -> f64 {
    loop {
        match from.recv_timeout(Duration::from_secs(120)) {
            Ok(Message::App(m)) if m.text("is") == "state" => {
                let state = m.get("state").and_then(|s| s.get("counter"));
                return state.expect("the store").num("count");
            }
            Ok(Message::Problem(p)) => panic!("{p}"),
            Ok(_) => {}
            Err(_) => panic!("no state came"),
        }
    }
}

#[test]
#[ignore = "the_state_is_kept runs it"]
fn a_run() {
    let (say, heard) = channel();
    let (orders, inbox) = channel();
    let args = ["-p", "counter", "--offline"].map(String::from).to_vec();
    let runner = Runner::new(args, true, move |m| say.send(m).is_ok()).expect("a socket");
    let running = std::thread::spawn(move || runner.run(inbox));
    let order = |o| orders.send(o).expect("it listens");
    let start = count(&heard);
    order(Order::Tell(Value::map([
        ("do", "set".into()),
        ("path", "counter.count".into()),
        ("value", 41.into()),
    ])));
    assert_eq!(count(&heard), 41.0);
    order(Order::Again { fresh: false });
    assert_eq!(
        (count(&heard), count(&heard)),
        (start, 41.0),
        "new, then as it was"
    );
    order(Order::Again { fresh: true });
    assert_eq!(count(&heard), start, "afresh");
    order(Order::Stop);
    running.join().expect("it stopped");
}
