//! `ruvi dev` on a small program: it runs, runs again after a change, and
//! keeps running while a change doesn't compile.

#![cfg(unix)]

use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// A program that says which version it is, then waits as a window would.
fn save(dir: &Path, version: &str) {
    let main = format!(
        "fn main() {{ std::fs::write(\"said\", {version}).unwrap(); let t = std::time::Instant::now(); while t.elapsed().as_secs() < 20 {{ if std::path::Path::new(\"close\").exists() {{ return; }} std::thread::sleep(std::time::Duration::from_millis(20)); }} }}"
    );
    std::fs::write(dir.join("src/main.rs"), main).expect("saved");
}

fn until(what: &str, mut done: impl FnMut() -> bool) {
    let began = Instant::now();
    while !done() {
        assert!(began.elapsed() < Duration::from_secs(60), "{what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn runs_again_after_a_change() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("dev-app");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).expect("a folder");
    let manifest =
        "[package]\nname = \"dev-app\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[workspace]\n";
    std::fs::write(dir.join("Cargo.toml"), manifest).expect("saved");
    save(&dir, "\"one\"");
    let log = std::fs::File::create(dir.join("log")).expect("a log");
    let mut dev = Command::new(env!("CARGO_BIN_EXE_ruvi"))
        .args(["dev", "--no-window", "--offline"])
        .current_dir(&dir)
        .env("CARGO_TARGET_DIR", dir.join("target"))
        .stdout(Stdio::null())
        .stderr(log)
        .spawn()
        .expect("started");
    let said = || std::fs::read_to_string(dir.join("said")).unwrap_or_default();
    let log = || std::fs::read_to_string(dir.join("log")).unwrap_or_default();
    until("it runs", || said() == "one");
    save(&dir, "nonsense");
    until("it says what is wrong", || log().contains("not built"));
    assert!(log().contains("nonsense"), "{}", log());
    assert!(dev.try_wait().expect("running").is_none());
    assert_eq!(said(), "one");
    save(&dir, "\"two\"");
    until("it runs the new one", || said() == "two");
    std::fs::write(dir.join("close"), "").expect("closed");
    until("closing the app ends it", || {
        dev.try_wait().expect("known").is_some()
    });
    let _ = std::fs::remove_dir_all(&dir);
}
