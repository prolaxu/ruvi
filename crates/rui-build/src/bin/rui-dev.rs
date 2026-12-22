//! `rui-dev`: runs an app, and again after every change you save.
//!
//! ```sh
//! rui-dev                 # the app in this folder
//! rui-dev -p gallery      # anything else goes to `cargo build`
//! ```
//!
//! While a change doesn't compile, the errors are printed and the app that is
//! open stays open. Closing its window ends `rui-dev`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitCode, Stdio};
use std::time::{Duration, Instant, SystemTime};

/// How often files are looked at.
const EVERY: Duration = Duration::from_millis(250);
/// Files that make up an app.
const WATCHED: &[&str] = &["rui", "rs", "toml", "png", "jpg", "jpeg"];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("Runs the app in this folder, and again after every change you save.\n\nUsage: rui-dev [cargo build options, like -p my-app or --release]");
        return ExitCode::SUCCESS;
    }
    let mut seen = files(Path::new("."));
    let mut app = build(&args).and_then(|exe| start(&exe));
    loop {
        std::thread::sleep(EVERY);
        if let Some(child) = &mut app {
            if let Ok(Some(status)) = child.try_wait() {
                if status.success() {
                    return ExitCode::SUCCESS; // its window was closed
                }
                eprintln!("rui-dev: the app stopped ({status}); waiting for a change");
                app = None;
            }
        }
        let now = files(Path::new("."));
        if now == seen {
            continue;
        }
        println!("rui-dev: {} changed", changed(&seen, &now).display());
        seen = now;
        if let Some(exe) = build(&args) {
            if let Some(mut old) = app.take() {
                let _ = old.kill();
                let _ = old.wait();
            }
            app = start(&exe);
        }
    }
}

/// Builds the app and says where its program is; `None` if it can't be built
/// (cargo has printed why).
fn build(args: &[String]) -> Option<PathBuf> {
    let began = Instant::now();
    let mut cargo = Command::new(std::env::var_os("CARGO").unwrap_or("cargo".into()));
    cargo
        .args(["build", "--message-format=json-render-diagnostics"])
        .args(args)
        .stderr(Stdio::inherit());
    if std::env::var_os("CARGO_BUILD_JOBS").is_none() {
        // Leaves the rest of the computer usable.
        let cores = std::thread::available_parallelism().map_or(2, |n| n.get());
        cargo.env("CARGO_BUILD_JOBS", (cores / 2).max(1).to_string());
    }
    let out = match cargo.output() {
        Ok(out) => out,
        Err(e) => {
            eprintln!("rui-dev: could not run cargo: {e}");
            return None;
        }
    };
    if !out.status.success() {
        eprintln!("rui-dev: not built; fix the errors above and save");
        return None;
    }
    let messages = String::from_utf8_lossy(&out.stdout);
    let Some(exe) = messages.lines().filter_map(executable).next_back() else {
        eprintln!("rui-dev: there is no program to run here; pick one with -p <app>");
        return None;
    };
    println!("rui-dev: built in {:.1} s", began.elapsed().as_secs_f32());
    Some(exe)
}

fn start(exe: &Path) -> Option<Child> {
    let child = Command::new(exe).spawn();
    child
        .map_err(|e| eprintln!("rui-dev: could not start {}: {e}", exe.display()))
        .ok()
}

/// The program one of cargo's JSON messages says it made.
fn executable(message: &str) -> Option<PathBuf> {
    let (_, rest) = message.split_once("\"executable\":\"")?;
    let mut path = String::new();
    let mut chars = rest.chars();
    loop {
        match chars.next()? {
            '"' => return Some(path.into()),
            '\\' => path.push(chars.next()?),
            c => path.push(c),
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
