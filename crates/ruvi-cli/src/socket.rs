//! The socket the app connects to. It is in a folder only this user can
//! open, because through it anyone could read and change the app's state.

use ruvi::dev::Value;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// What a run leaves for the next one.
#[derive(Default)]
struct Kept {
    app: Option<UnixStream>,
    state: Option<Value>,
    place: Option<Value>,
    rules: Option<Value>,
}

/// The app's end of the line, and what to give the next run.
#[derive(Clone, Default)]
pub struct Line(Arc<Mutex<Kept>>);

impl Line {
    fn kept(&self) -> MutexGuard<'_, Kept> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Sends a message to the app, if one is connected.
    pub fn send(&self, message: &Value) {
        let mut kept = self.kept();
        if message.text("do") == "rules" {
            kept.rules = message.get("rules").cloned();
        }
        if let Some(app) = &mut kept.app {
            if writeln!(app, "{message}").is_err() {
                kept.app = None;
            }
        }
    }

    /// The next run starts afresh.
    pub fn forget(&self) {
        let mut kept = self.kept();
        (kept.state, kept.place) = (None, None);
    }

    pub fn has_state(&self) -> bool {
        self.kept().state.is_some()
    }

    /// The window's size when the app was last seen, as `RUVI_WINDOW_SIZE`.
    pub fn window_size(&self) -> Option<String> {
        let kept = self.kept();
        let size = kept.place.as_ref()?.get("size")?.items();
        let [w, h] = size else { return None };
        Some(format!("{:.0}x{:.0}", w.as_f64()?, h.as_f64()?))
    }

    /// A message from the app: keeps what the next run needs, and gives a
    /// new run what the last one left.
    fn heard(&self, m: &Value) {
        match m.text("is") {
            "hello" => {
                let (state, place, rules) = {
                    let k = self.kept();
                    (k.state.clone(), k.place.clone(), k.rules.clone())
                };
                if let Some(rules) = rules {
                    self.send(&Value::map([("do", "rules".into()), ("rules", rules)]));
                }
                if let Some(state) = state {
                    self.send(&Value::map([
                        ("do", "load".into()),
                        ("state", state),
                        ("place", place.unwrap_or_default()),
                    ]));
                }
            }
            "state" => self.kept().state = m.get("state").cloned(),
            "place" => self.kept().place = m.get("place").cloned(),
            _ => {}
        }
    }
}

/// Listens until dropped.
pub struct Socket {
    dir: PathBuf,
}

impl Socket {
    /// Listens, and calls `heard` with each message from an app.
    pub fn open(
        line: Line,
        heard: impl Fn(Value) + Send + Clone + 'static,
    ) -> std::io::Result<Self> {
        let base = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
        let base = base
            .filter(|d| d.is_dir())
            .unwrap_or_else(std::env::temp_dir);
        // Fails if it exists, so nobody else can have made it.
        let mut n = 0;
        let dir = loop {
            let dir = base.join(format!("ruvi-dev-{}-{n}", std::process::id()));
            match std::fs::DirBuilder::new().mode(0o700).create(&dir) {
                Ok(()) => break dir,
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists && n < 100 => n += 1,
                Err(e) => return Err(e),
            }
        };
        let socket = Self { dir };
        let listener = UnixListener::bind(socket.path())?;
        std::thread::spawn(move || {
            for app in listener.incoming().map_while(Result::ok) {
                let Ok(write) = app.try_clone() else { continue };
                line.kept().app = Some(write);
                let (line, heard) = (line.clone(), heard.clone());
                std::thread::spawn(move || {
                    for text in BufReader::new(app).lines().map_while(Result::ok) {
                        if let Some(m) = Value::parse(&text) {
                            line.heard(&m);
                            heard(m);
                        }
                    }
                });
            }
        });
        Ok(socket)
    }

    pub fn path(&self) -> PathBuf {
        self.dir.join("app")
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }
}

impl Drop for Socket {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(self.path());
        let _ = std::fs::remove_dir(&self.dir);
    }
}
