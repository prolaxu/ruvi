//! Builds an app and runs it, and again after every change that is saved.
//!
//! While a change doesn't compile, the app that is open stays open. A build
//! that a newer change makes useless is stopped. Builds leave the computer
//! usable: they run at a low priority, on half its cores.

use crate::faults::{self, Fault, Reader};
use crate::rows::plain;
use crate::socket::{Line, Socket};
use ruvi::dev::Value;
use std::collections::HashMap;
use std::io::{BufRead, BufReader, IsTerminal, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

/// How often files are looked at, and how often a build is.
const EVERY: Duration = Duration::from_millis(200);
const BUILDING: Duration = Duration::from_millis(40);
/// Files are still for this long before a build starts: an editor or a
/// formatter often saves several.
const STILL: Duration = Duration::from_millis(60);
/// How often that is waited for.
const LOOKS: usize = 15;
/// Files that make up an app.
const WATCHED: &[&str] = &[
    "rui", "rs", "toml", "png", "jpg", "jpeg", "webp", "svg", "ttf", "otf",
];
/// Folders without any, or with what only tests use.
const SKIPPED: &[&str] = &["target", "node_modules", "tests", "benches"];
/// An app that ends this soon after it got its old state may have crashed on
/// it.
const SOON: Duration = Duration::from_secs(3);
/// The memory one of cargo's jobs may need: compiling or linking something big
/// takes that much, and once memory is full the whole computer waits.
const JOB: u64 = 2 * 1024 * 1024 * 1024;
/// How much is free where that isn't known.
const MAYBE_FREE: u64 = 4 * JOB;
/// How much lower the priority of a build is, for `nice`: all the way.
const NICE: &str = "19";

/// What the runner says.
#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    /// How it is going: `Running`, `Building`.
    Status(String),
    /// What went wrong: the build failed, the app crashed.
    Problem(String),
    /// What the last build found, and nothing if it is fine; or why the app
    /// crashed.
    Faults(Vec<Fault>),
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

/// A build that is going on.
struct Build {
    cargo: Child,
    began: Instant,
    /// What it made and found, once cargo has ended.
    done: Receiver<Built>,
    /// Run the app without its old state.
    fresh: bool,
    /// Run it again even if the program is still the same.
    again: bool,
}

/// What came of a build.
struct Built {
    messages: String,
    faults: Vec<Fault>,
}

/// The app that runs, and the program it is.
struct App {
    child: Child,
    began: Instant,
    exe: PathBuf,
    /// To see whether a build changed it.
    stamp: Option<(SystemTime, u64)>,
    /// Why it crashed, if it did.
    crash: Receiver<Fault>,
}

pub struct Runner {
    args: Vec<String>,
    /// There is a window: it shows what is printed, and stays when the app
    /// is closed.
    window: bool,
    say: Say,
    line: Line,
    socket: Socket,
    app: Option<App>,
    build: Option<Build>,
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
            build: None,
        })
    }

    fn say(&self, m: Message) {
        (self.say)(m);
    }

    /// Runs until the app is closed (without a tools window) or it is told
    /// to stop.
    pub fn run(mut self, orders: Receiver<Order>) {
        let mut seen = files(Path::new("."));
        let mut look = Instant::now() + EVERY;
        self.build(false, true);
        let mut told = true;
        loop {
            let wait = if self.build.is_some() {
                BUILDING
            } else {
                EVERY
            };
            let order = match told {
                true => orders.recv_timeout(wait),
                false => {
                    std::thread::sleep(wait);
                    Err(RecvTimeoutError::Timeout)
                }
            };
            match order {
                Ok(Order::Tell(m)) => {
                    self.line.send(&m);
                    continue;
                }
                Ok(Order::Again { fresh }) => self.build(fresh, true),
                Ok(Order::Stop) => return,
                Err(RecvTimeoutError::Disconnected) => told = false,
                Err(RecvTimeoutError::Timeout) => {}
            }
            self.built();
            if self.ended() && !self.window {
                return;
            }
            if Instant::now() < look {
                continue;
            }
            let began = Instant::now();
            let now = files(Path::new("."));
            // In a big folder looking takes long: at most a twentieth of the
            // time goes to it.
            look = Instant::now() + EVERY.max(began.elapsed() * 20);
            if now != seen {
                let now = settled(now);
                let what = changed(&seen, &now);
                self.say(Message::Status(format!("{} changed", what.display())));
                // A picture may be read by the running app.
                let code = |p: &Path| p.extension().is_some_and(|e| e == "rs" || e == "rui");
                seen = now;
                self.build(false, !code(&what));
            }
        }
    }

    /// Starts to build, instead of a build that goes on.
    fn build(&mut self, fresh: bool, again: bool) {
        let old = self.build.take().map(|mut old| {
            end(&mut old.cargo);
            (old.fresh, old.again)
        });
        let (was_fresh, was_again) = old.unwrap_or_default();
        self.say(Message::Status("Building".into()));
        let began = Instant::now();
        match start_cargo(&self.args, self.window.then_some(&self.say)) {
            Ok((cargo, done)) => {
                self.build = Some(Build {
                    cargo,
                    began,
                    done,
                    fresh: fresh || was_fresh,
                    again: again || was_again,
                });
            }
            Err(e) => self.say(Message::Problem(e)),
        }
    }

    /// When cargo has ended, puts the new app in the old one's place.
    fn built(&mut self) {
        let Some(build) = &mut self.build else { return };
        let Ok(Some(status)) = build.cargo.try_wait() else {
            return;
        };
        let Some(build) = self.build.take() else {
            return;
        };
        let secs = build.began.elapsed().as_secs_f32();
        let Ok(out) = build.done.recv() else {
            return self.say(Message::Problem("cargo said nothing".into()));
        };
        self.say(Message::Faults(out.faults));
        if !status.success() {
            return self.say(Message::Problem(
                "not built; fix the errors and save".into(),
            ));
        }
        let read = |manifest: &str| std::fs::read_to_string(manifest).ok();
        let Some(exe) = main_program(&out.messages, read) else {
            let what = "there is no program to run here; pick one with -p <app>";
            return self.say(Message::Problem(what.into()));
        };
        let same = self
            .app
            .as_ref()
            .is_some_and(|app| app.exe == exe && app.stamp == stamp(&exe));
        if same && !build.again {
            return self.say(Message::Status("Running, nothing in it changed".into()));
        }
        self.stop();
        if build.fresh {
            // Only now: the old app may have said more while cargo ran.
            self.line.forget();
        }
        if self.start(exe) {
            self.say(Message::Status(format!("Running, built in {secs:.1} s")));
        }
    }

    /// Runs the program.
    fn start(&mut self, exe: PathBuf) -> bool {
        let program = match copied(&exe) {
            Ok(program) => program,
            Err(e) => {
                let what = format!("could not copy {}: {e}", exe.display());
                self.say(Message::Problem(what));
                return false;
            }
        };
        let mut app = Command::new(program);
        app.env("RUVI_DEV", self.socket.address());
        if let Some(size) = self.line.window_size() {
            app.env("RUVI_WINDOW_SIZE", size);
        }
        if self.window {
            app.stdout(Stdio::piped()).stderr(Stdio::piped());
        }
        let (crashed, crash) = channel();
        match app.spawn() {
            Ok(mut child) => {
                if let Some(out) = child.stdout.take() {
                    let say = self.say.clone();
                    std::thread::spawn(move || {
                        lines(out, |line| {
                            println!("{line}");
                            say(Message::Output(line.into()));
                        });
                    });
                }
                if let Some(out) = child.stderr.take() {
                    let say = self.say.clone();
                    let mut reader = Reader::of(".".into());
                    std::thread::spawn(move || {
                        lines(out, |line| {
                            eprintln!("{line}");
                            if let Some(f) = reader.line(line) {
                                let _ = crashed.send(f);
                            }
                            say(Message::Output(line.into()));
                        });
                        if let Some(f) = reader.end() {
                            let _ = crashed.send(f);
                        }
                    });
                }
                self.app = Some(App {
                    child,
                    began: Instant::now(),
                    stamp: stamp(&exe),
                    exe,
                    crash,
                });
                true
            }
            Err(e) => {
                let what = format!("could not start {}: {e}", exe.display());
                self.say(Message::Problem(what));
                false
            }
        }
    }

    /// Notices when the app ended. True if its user closed it.
    fn ended(&mut self) -> bool {
        let Some(app) = &mut self.app else {
            return false;
        };
        let Ok(Some(status)) = app.child.try_wait() else {
            return false;
        };
        let Some(app) = self.app.take() else {
            return false;
        };
        self.line.hang_up();
        if status.success() {
            self.say(Message::Closed);
            return true;
        }
        // The sender goes when all that was printed is read.
        let last = Instant::now() + Duration::from_millis(500);
        let left = || last.saturating_duration_since(Instant::now());
        let crash = std::iter::from_fn(|| app.crash.recv_timeout(left()).ok()).last();
        if let Some(crash) = crash {
            self.say(Message::Faults(vec![crash]));
        }
        if app.began.elapsed() < SOON && self.line.has_state() {
            let what = "the app stopped right after it got its state back; running it without";
            self.say(Message::Problem(what.into()));
            self.line.forget();
            if self.start(app.exe) {
                self.say(Message::Status("Running, with fresh state".into()));
            }
        } else {
            let what = format!("the app stopped ({status}); waiting for a change");
            self.say(Message::Problem(what));
        }
        false
    }

    fn stop(&mut self) {
        if let Some(mut old) = self.app.take() {
            let _ = old.child.kill();
            let _ = old.child.wait();
            self.line.hang_up();
        }
    }
}

impl Drop for Runner {
    fn drop(&mut self) {
        if let Some(mut build) = self.build.take() {
            end(&mut build.cargo);
        }
        self.stop();
    }
}

/// When a program was made, and its size.
fn stamp(exe: &Path) -> Option<(SystemTime, u64)> {
    let meta = std::fs::metadata(exe).ok()?;
    Some((meta.modified().ok()?, meta.len()))
}

/// Windows doesn't let cargo replace a program that runs, so there a copy of
/// it does.
fn copied(exe: &Path) -> std::io::Result<PathBuf> {
    if !cfg!(windows) {
        return Ok(exe.to_path_buf());
    }
    let stem = exe.file_stem().unwrap_or_default().to_string_lossy();
    let copy = exe.with_file_name(format!("{stem}-in-ruvi-dev.exe"));
    std::fs::copy(exe, &copy)?;
    Ok(copy)
}

/// Calls `each` with every line, also those that aren't UTF-8.
fn lines(from: impl Read, mut each: impl FnMut(&str)) {
    for line in BufReader::new(from).split(b'\n').map_while(Result::ok) {
        each(String::from_utf8_lossy(&line).trim_end());
    }
}

/// How many jobs cargo gets on this computer, as it is now.
fn jobs() -> usize {
    let cores = std::thread::available_parallelism().map_or(2, |n| n.get());
    let list = std::fs::read_to_string("/proc/meminfo").ok();
    let free = list.and_then(|m| available(&m));
    jobs_for(cores, free.unwrap_or(MAYBE_FREE))
}

/// Half the cores, and no more than there is memory for: the rest of the
/// computer stays usable.
fn jobs_for(cores: usize, free: u64) -> usize {
    let fit = usize::try_from(free / JOB).unwrap_or(usize::MAX);
    (cores / 2).min(fit).max(1)
}

/// Whether there is a program `name`.
fn installed(name: &str) -> bool {
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path).any(|dir| dir.join(name).is_file())
}

/// The memory that programs can still get, in Linux's list.
fn available(meminfo: &str) -> Option<u64> {
    let line = meminfo
        .lines()
        .find_map(|l| l.strip_prefix("MemAvailable:"))?;
    let kb: u64 = line.trim().strip_suffix("kB")?.trim().parse().ok()?;
    Some(kb * 1024)
}

/// `cargo build`, at a low priority. `RUVI_DEV_NICE=0` leaves it as it is,
/// and `-j` or `CARGO_BUILD_JOBS` sets the jobs.
fn cargo(args: &[String], format: &str) -> Vec<Command> {
    let cargo = std::env::var_os("CARGO").unwrap_or("cargo".into());
    let nice = std::env::var("RUVI_DEV_NICE").unwrap_or(NICE.into());
    let plain = Command::new(&cargo);
    let mut all = vec![plain];
    if cfg!(unix) && nice.trim() != "0" {
        let mut quiet = Command::new("nice");
        quiet.args(["-n", nice.trim()]);
        // After everybody else at the disk, too.
        if cfg!(target_os = "linux") && installed("ionice") {
            quiet.args(["ionice", "-c", "2", "-n", "7"]);
        }
        quiet.arg(&cargo);
        all.insert(0, quiet);
    }
    for c in &mut all {
        c.args(["build", format]).args(args);
        if std::env::var_os("CARGO_BUILD_JOBS").is_none() {
            c.env("CARGO_BUILD_JOBS", jobs().to_string());
        }
        c.stdin(Stdio::null()).stdout(Stdio::piped());
        #[cfg(windows)]
        if nice.trim() != "0" {
            use std::os::windows::process::CommandExt;
            const BELOW_NORMAL_PRIORITY_CLASS: u32 = 0x4000;
            c.creation_flags(BELOW_NORMAL_PRIORITY_CLASS);
        }
    }
    all
}

/// Starts the first of `all` that there is: not every system has `nice`.
fn spawn(all: Vec<Command>) -> Result<Child, String> {
    let mut why = String::new();
    for mut c in all {
        match c.spawn() {
            Ok(child) => return Ok(child),
            Err(e) => why = format!("could not run cargo: {e}"),
        }
    }
    Err(why)
}

/// Starts a build. `say` gets what cargo prints; without it, that only goes
/// to the terminal.
fn start_cargo(args: &[String], say: Option<&Say>) -> Result<(Child, Receiver<Built>), String> {
    let mut all = cargo(args, "--message-format=json-diagnostic-rendered-ansi");
    for c in &mut all {
        c.stderr(Stdio::piped());
        // A group of its own, so that rustc can be stopped with it.
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(c, 0);
    }
    let mut child = spawn(all)?;
    let (out, err) = (child.stdout.take(), child.stderr.take());
    let print = {
        let say = say.cloned();
        let colors = std::io::stderr().is_terminal();
        move |line: &str| {
            match colors {
                true => eprintln!("{line}"),
                false => eprintln!("{}", plain(line)),
            }
            if let Some(say) = &say {
                say(Message::Output(line.into()));
            }
        }
    };
    let also = print.clone();
    let scripts = std::thread::spawn(move || {
        let mut reader = Reader::default();
        let mut faults = Vec::new();
        if let Some(err) = err {
            lines(err, |line| {
                also(line);
                faults.extend(reader.line(&plain(line)));
            });
        }
        faults.extend(reader.end());
        faults
    });
    let (tell, done) = channel();
    std::thread::spawn(move || {
        let (mut messages, mut found) = (String::new(), Vec::new());
        if let Some(out) = out {
            lines(out, |line| {
                let m = Value::parse(line);
                match m.as_ref().and_then(faults::from_cargo) {
                    Some((fault, printed)) => {
                        printed.lines().for_each(&print);
                        found.extend(fault);
                    }
                    None => {
                        messages += line;
                        messages.push('\n');
                    }
                }
            });
        }
        found.extend(scripts.join().unwrap_or_default());
        // Errors first; a library and its tests say the same twice.
        found.sort_by_key(|f| !f.error);
        found.dedup();
        let _ = tell.send(Built {
            messages,
            faults: found,
        });
    });
    Ok((child, done))
}

/// Ends cargo and what it started.
fn end(cargo: &mut Child) {
    #[cfg(unix)]
    let all = Command::new("kill")
        .args(["-s", "TERM", "--", &format!("-{}", cargo.id())])
        .stderr(Stdio::null())
        .status();
    #[cfg(windows)]
    let all = Command::new("taskkill")
        .args(["/T", "/F", "/PID", &cargo.id().to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    #[cfg(not(any(unix, windows)))]
    let all: std::io::Result<std::process::ExitStatus> = Err(std::io::ErrorKind::Other.into());
    // By itself: what it started then ends by itself, a little later.
    if !all.is_ok_and(|s| s.success()) {
        let _ = cargo.kill();
    }
    let _ = cargo.wait();
}

/// Builds the app and says where its program is, or why there is none. What
/// cargo prints goes to the terminal.
pub(crate) fn build(args: &[String]) -> Result<PathBuf, String> {
    let child = spawn(cargo(args, "--message-format=json-render-diagnostics"))?;
    let out = child.wait_with_output();
    let out = out.map_err(|e| format!("could not run cargo: {e}"))?;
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
                if !name.starts_with('.') && !SKIPPED.contains(&&*name) {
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

/// The files once nothing more is saved.
fn settled(now: Files) -> Files {
    still(now, || {
        std::thread::sleep(STILL);
        files(Path::new("."))
    })
}

/// Looks again until nothing is new, or often enough: some programs never stop
/// writing.
fn still<T: PartialEq>(mut now: T, mut look: impl FnMut() -> T) -> T {
    for _ in 0..LOOKS {
        let next = look();
        if next == now {
            break;
        }
        now = next;
    }
    now
}

/// One file that is new, gone or saved again: one that isn't code, if there
/// is one.
fn changed(old: &Files, new: &Files) -> PathBuf {
    let code = |p: &Path| p.extension().is_some_and(|e| e == "rs" || e == "rui");
    let mut saved: Vec<_> = new.iter().filter(|(p, t)| old.get(*p) != Some(t)).collect();
    saved.sort_by_key(|(p, _)| (code(p), *p));
    let saved = saved.into_iter().next();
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

    #[test]
    fn builds_leave_room() {
        let list = "MemTotal:  16000000 kB\nMemAvailable:    2097152 kB\n";
        assert_eq!(available(list), Some(2 << 30));
        assert_eq!(available("nothing"), None);
        assert_eq!(jobs_for(16, 32 * JOB), 8, "half the cores");
        assert_eq!(jobs_for(16, 3 * JOB + 1), 3, "2 GB for each");
        assert_eq!((jobs_for(1, JOB), jobs_for(8, 0)), (1, 1));
    }

    #[test]
    fn a_build_waits_until_files_are_still() {
        let mut saves = [2, 3, 3, 4].into_iter();
        assert_eq!(still(1, || saves.next().expect("one more")), 3);
        assert_eq!(saves.next(), Some(4), "it didn't look again");
        let mut n = 0;
        let last = still(0, || {
            n += 1;
            n
        });
        assert_eq!(last, LOOKS, "one that is always written to");
    }

    #[test]
    fn builds_are_quiet() {
        let all = cargo(&["-p".into(), "x".into()], "--message-format=json");
        let last = all.last().expect("cargo itself");
        let args: Vec<_> = last.get_args().collect();
        assert_eq!(args, ["build", "--message-format=json", "-p", "x"]);
        if cfg!(unix) && std::env::var_os("RUVI_DEV_NICE").is_none() {
            assert_eq!(all[0].get_program(), "nice");
            let args: Vec<_> = all[0].get_args().collect();
            assert_eq!(args[..2], ["-n", NICE]);
        }
    }

    #[test]
    fn says_which_file_changed() {
        let at = |secs| SystemTime::UNIX_EPOCH + Duration::from_secs(secs);
        let of = |all: &[(&str, u64)]| -> Files {
            all.iter()
                .map(|(p, t)| (format!("./{p}").into(), at(*t)))
                .collect()
        };
        let old = of(&[("a.rs", 1), ("b.png", 1)]);
        assert_eq!(
            changed(&old, &of(&[("a.rs", 2), ("b.png", 1)])),
            Path::new("a.rs")
        );
        assert_eq!(
            changed(&old, &of(&[("a.rs", 2), ("b.png", 2)])),
            Path::new("b.png")
        );
        assert_eq!(
            changed(&old, &of(&[("b.png", 1)])),
            Path::new("a.rs"),
            "gone"
        );
    }
}
