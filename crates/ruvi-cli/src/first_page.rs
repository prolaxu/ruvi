//! Runs an app without a window and lists what is wrong with its first page,
//! for `ruvi check`.

use crate::runner::build;
use crate::socket::{Line, Socket};
use crate::term::green;
use ruvi::dev::Value;
use std::process::{Command, ExitCode};
use std::sync::mpsc::{channel, RecvTimeoutError};
use std::time::{Duration, Instant};

/// How long the app may take to start and be looked over.
const LIMIT: Duration = Duration::from_secs(60);

pub fn run(args: &[String], hints: bool) -> ExitCode {
    match check(args) {
        Ok(issues) => report(&issues, hints),
        Err(e) => {
            crate::term::error(e);
            ExitCode::from(2)
        }
    }
}

fn check(args: &[String]) -> Result<Vec<Value>, String> {
    let exe = build(args, None)?;
    let line = Line::default();
    let (say, inbox) = channel();
    let socket = Socket::open(line.clone(), move |m| {
        let _ = say.send(m);
    });
    let socket = socket.map_err(|e| format!("no socket: {e}"))?;
    let app = Command::new(&exe)
        .env("RUVI_DEV", socket.path())
        .env("RUVI_DEV_HEADLESS", "1")
        .spawn();
    let mut app = app.map_err(|e| format!("could not start {}: {e}", exe.display()))?;
    let end = Instant::now() + LIMIT;
    let found = loop {
        match inbox.recv_timeout(Duration::from_millis(100)) {
            Ok(m) if m.text("is") == "hello" => {
                line.send(&Value::map([("do", "check".into())]));
            }
            Ok(m) if m.text("is") == "checked" => {
                break Ok(m.get("issues").map_or(Vec::new(), |i| i.items().to_vec()));
            }
            Ok(_) => {}
            Err(RecvTimeoutError::Timeout) if Instant::now() < end => {
                if let Ok(Some(status)) = app.try_wait() {
                    break Err(format!("the app stopped ({status}); is it a debug build?"));
                }
            }
            Err(_) => break Err("the app didn't answer".to_string()),
        }
    };
    let _ = app.kill();
    let _ = app.wait();
    found
}

fn report(issues: &[Value], hints: bool) -> ExitCode {
    let mut bad = 0;
    let mut left_out = 0;
    for i in issues {
        let hint = i.text("level") == "hint";
        bad += usize::from(!hint);
        if hint && !hints {
            left_out += 1;
            continue;
        }
        println!(
            "{}[{}]: {}",
            i.text("level"),
            i.text("kind"),
            i.text("message")
        );
        let at = i.text("place");
        let at = if at.is_empty() { "" } else { at };
        println!("  {at} (window {} wide)\n", i.num("width"));
    }
    match (bad, left_out) {
        (0, 0) => println!("{}", green("Nothing wrong on the first page.")),
        (0, n) => println!(
            "{} {n} hints; --hints lists them.",
            green("Nothing wrong on the first page.")
        ),
        (b, n) => println!("{b} problems and {n} hints not listed."),
    }
    if bad == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
