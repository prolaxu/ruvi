//! Builds an app and runs it, and again after every change that is saved.
//!
//! While a change doesn't compile, the app that is open stays open.

use crate::socket::{Line, Socket};
use ruvi::dev::Value;
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

/// How often files are looked at.
const EVERY: Duration = Duration::from_millis(250);
/// Files that make up an app.
const WATCHED: &[&str] = &["rui", "rs", "toml", "png", "jpg", "jpeg"];
/// An app that ends this soon after it got its old state may have crashed on
/// it.
const SOON: Duration = Duration::from_secs(3);

/// What the runner says.
#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    /// How it is going: `Running`, `Building`.
    Status(String),
    /// What went wrong: the build failed, the app crashed.
    Problem(String),
    /// A line cargo or the app printed.
    Output(String),
    /// The app was closed by its user.
    Closed,
    /// From the app itself.
    App(Value),
}

/// What the runner is told.
#[derive(Clone, Debug, PartialEq)]
pub enum Order {
    /// A message for the app.
    Tell(Value),
    /// Build and run again; with `fresh`, without the old state.
    Again {
        fresh: bool,
    },
    Stop,
}

type Say = Arc<dyn Fn(Message) -> bool + Send + Sync>;

pub struct Runner {
    args: Vec<String>,
    /// There is a window: it shows what is printed, and stays when the app
    /// is closed.
    window: bool,
    say: Say,
    line: Line,
    socket: Socket,
    app: Option<(Child, Instant)>,
}

impl Runner {
    /// `args` go to `cargo build`. `say` gets every message; false from it
    /// means nobody listens any more.
    pub fn new(
        args: Vec<String>,
        window: bool,
        say: impl Fn(Message) -> bool + Send + Sync + 'static,
    ) -> std::io::Result<Self> {
        let say: Say = Arc::new(say);
        let line = Line::default();
        let heard = say.clone();
        let socket = Socket::open(line.clone(), move |m| {
            heard(Message::App(m));
        })?;
        Ok(Self {
            args,
            window,
            say,
            line,
            socket,
            app: None,
        })
    }

    fn say(&self, m: Message) {
        (self.say)(m);
    }

    /// Runs until the app is closed (without a tools window) or it is told
    /// to stop.
    pub fn run(mut self, orders: Receiver<Order>) {
        let mut seen = files(Path::new("."));
        self.build_and_start();
        let mut told = true;
        loop {
            let order = match told {
                true => orders.recv_timeout(EVERY),
                false => {
                    std::thread::sleep(EVERY);
                    Err(RecvTimeoutError::Timeout)
                }
            };
            match order {
                Ok(Order::Tell(m)) => {
                    self.line.send(&m);
                    continue;
                }
                Ok(Order::Again { fresh }) => {
                    if fresh {
                        self.line.forget();
                    }
                    self.build_and_start();
                }
                Ok(Order::Stop) => return,
                Err(RecvTimeoutError::Disconnected) => told = false,
                Err(RecvTimeoutError::Timeout) => {}
            }
            if self.ended() && !self.window {
                return;
            }
            let now = files(Path::new("."));
            if now != seen {
                let what = changed(&seen, &now);
                self.say(Message::Status(format!("{} changed", what.display())));
                seen = now;
                self.build_and_start();
            }
        }
    }

    /// Notices when the app ended. True if its user closed it.
    fn ended(&mut self) -> bool {
        let Some((app, began)) = &mut self.app else {
            return false;
        };
        let Ok(Some(status)) = app.try_wait() else {
            return false;
        };
        let soon = began.elapsed() < SOON;
        self.app = None;
        if status.success() {
            self.say(Message::Closed);
            return true;
        }
        if soon && self.line.has_state() {
            let what = "the app stopped right after it got its state back; running it without";
            self.say(Message::Problem(what.into()));
            self.line.forget();
            self.build_and_start();
        } else {
            let what = format!("the app stopped ({status}); waiting for a change");
            self.say(Message::Problem(what));
        }
        false
    }

    /// Builds, and if that works puts the new app in the old one's place.
    fn build_and_start(&mut self) {
        self.say(Message::Status("Building".into()));
        let began = Instant::now();
        let exe = match build(&self.args, self.window.then_some(&self.say)) {
            Ok(exe) => exe,
            Err(e) => return self.say(Message::Problem(e)),
        };
        self.stop();
        let mut app = Command::new(&exe);
        app.env("RUVI_DEV", self.socket.path());
        if let Some(size) = self.line.window_size() {
            app.env("RUVI_WINDOW_SIZE", size);
        }
        if self.window {
            app.stdout(Stdio::piped()).stderr(Stdio::piped());
        }
        match app.spawn() {
            Ok(mut child) => {
                if let Some(out) = child.stdout.take() {
                    print_lines(out, self.say.clone(), |l| println!("{l}"));
                }
                if let Some(out) = child.stderr.take() {
                    print_lines(out, self.say.clone(), |l| eprintln!("{l}"));
                }
                self.app = Some((child, Instant::now()));
                let secs = began.elapsed().as_secs_f32();
                self.say(Message::Status(format!("Running, built in {secs:.1} s")));
            }
            Err(e) => {
                let what = format!("could not start {}: {e}", exe.display());
                self.say(Message::Problem(what));
            }
        }
    }

    fn stop(&mut self) {
        if let Some((mut old, _)) = self.app.take() {
            let _ = old.kill();
            let _ = old.wait();
        }
    }
}

impl Drop for Runner {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Shows what a program prints in the window as well as here.
fn print_lines(from: impl Read + Send + 'static, say: Say, print: fn(&str)) {
    std::thread::spawn(move || {
        // Bytes, so a line that isn't UTF-8 doesn't end it.
        for line in BufReader::new(from).split(b'\n').map_while(Result::ok) {
            let line = String::from_utf8_lossy(&line).trim_end().to_string();
            print(&line);
            say(Message::Output(line));
        }
    });
}

/// Builds the app and says where its program is, or why there is none.
/// `say` gets what cargo prints; without it, that goes to the terminal.
pub(crate) fn build(args: &[String], say: Option<&Say>) -> Result<PathBuf, String> {
    let mut cargo = Command::new(std::env::var_os("CARGO").unwrap_or("cargo".into()));
    cargo
        .args(["build", "--message-format=json-render-diagnostics"])
        .args(args)
        .stdout(Stdio::piped());
    if std::env::var_os("CARGO_BUILD_JOBS").is_none() {
        // Leaves the rest of the computer usable.
        let cores = std::thread::available_parallelism().map_or(2, |n| n.get());
        cargo.env("CARGO_BUILD_JOBS", (cores / 2).max(1).to_string());
    }
    if say.is_some() {
        cargo.stderr(Stdio::piped());
    }
    let failed = |e| format!("could not run cargo: {e}");
    let mut cargo = cargo.spawn().map_err(failed)?;
    if let (Some(out), Some(say)) = (cargo.stderr.take(), say) {
        print_lines(out, say.clone(), |l| eprintln!("{l}"));
    }
    let out = cargo.wait_with_output().map_err(failed)?;
    if !out.status.success() {
        return Err("not built; fix the errors and save".into());
    }
    let messages = String::from_utf8_lossy(&out.stdout);
    let exe = main_program(&messages, |manifest| std::fs::read_to_string(manifest).ok());
    exe.ok_or_else(|| "there is no program to run here; pick one with -p <app>".into())
}

/// The program to run, of all that cargo's JSON messages say it made: they
/// come in no fixed order, and a package can have several. Like `cargo run`
/// it takes the one in `default-run`; else `src/main.rs`; else the last.
fn main_program(messages: &str, read: impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let made = messages.lines().filter_map(|m| {
        let exe = PathBuf::from(text(m, "executable")?);
        let manifest = text(m, "manifest_path").and_then(|p| read(&p));
        let chosen = manifest.as_deref().and_then(default_run);
        let rank = match chosen {
            Some(name) if exe.file_stem().is_some_and(|s| s == name) => 2,
            _ => text(m, "src_path").is_some_and(|p| p.ends_with("main.rs")) as u8,
        };
        Some((rank, exe))
    });
    // The last of the best.
    made.max_by_key(|(rank, _)| *rank).map(|(_, exe)| exe)
}

/// `default-run` in a `Cargo.toml`.
fn default_run(manifest: &str) -> Option<&str> {
    manifest.lines().find_map(|line| {
        let (key, value) = line.split_once('=')?;
        (key.trim() == "default-run").then(|| value.split('"').nth(1))?
    })
}

/// The string `key` has in one of cargo's JSON messages.
fn text(message: &str, key: &str) -> Option<String> {
    let (_, rest) = message.split_once(&format!("\"{key}\":\""))?;
    let mut out = String::new();
    let mut chars = rest.chars();
    loop {
        match chars.next()? {
            '"' => return Some(out),
            '\\' => out.push(chars.next()?),
            c => out.push(c),
        }
    }
}

type Files = HashMap<PathBuf, SystemTime>;

/// The app's files under `dir`, and when each was last saved.
fn files(dir: &Path) -> Files {
    let mut out = Files::new();
    let mut dirs = vec![dir.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let (path, name) = (entry.path(), entry.file_name());
            let Ok(meta) = entry.metadata() else { continue };
            if meta.is_dir() {
                let name = name.to_string_lossy();
                if !name.starts_with('.') && name != "target" && name != "node_modules" {
                    dirs.push(path);
                }
            } else if path
                .extension()
                .is_some_and(|e| WATCHED.iter().any(|w| e == *w))
            {
                out.insert(path, meta.modified().unwrap_or(SystemTime::UNIX_EPOCH));
            }
        }
    }
    out
}

/// One file that is new, gone or saved again.
fn changed(old: &Files, new: &Files) -> PathBuf {
    let saved = new.iter().find(|(p, t)| old.get(*p) != Some(t));
    let gone = || old.iter().find(|(p, _)| !new.contains_key(*p));
    let path = saved.or_else(gone).map(|(p, _)| p.clone());
    let path = path.unwrap_or_default();
    path.strip_prefix(".")
        .map(Path::to_path_buf)
        .unwrap_or(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn made(src: &str, exe: &str) -> String {
        format!(
            r#"{{"manifest_path":"/a/Cargo.toml","target":{{"src_path":"/a/{src}"}},"executable":"/t/{exe}"}}"#
        )
    }

    #[test]
    fn it_runs_what_cargo_run_would() {
        let (app, cli) = (made("src/main.rs", "notes"), made("src/bin/cli.rs", "cli"));
        let plain = |_: &str| Some("[package]\nname = \"notes\"".to_string());
        let names_cli = |_: &str| Some("default-run = \"cli\"".to_string());
        let lib = r#"{"manifest_path":"/a/Cargo.toml","executable":null}"#;
        for all in [
            format!("{app}\n{cli}\n{lib}"),
            format!("{lib}\n{cli}\n{app}"),
        ] {
            assert_eq!(main_program(&all, plain), Some("/t/notes".into()));
            assert_eq!(main_program(&all, names_cli), Some("/t/cli".into()));
        }
        assert_eq!(main_program(&cli, |_| None), Some("/t/cli".into()));
        assert_eq!(main_program(lib, plain), None);
    }
}
