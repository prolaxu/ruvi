//! The socket the app connects to: only this user can use it, because through
//! it anyone could read and change the app's state. It is a file in a folder
//! of its own, or on Windows a port on this computer, with a secret.

use ruvi::dev::{read, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// Orders that stay in force, so the next run is told them too.
const LASTING: &[&str] = &["rules", "speed", "outlines", "changes", "mode"];
/// How long an app that ended may take to be heard to the end.
const REST: Duration = Duration::from_secs(1);
/// How long a program that connects may take to say the secret.
const PATIENCE: Duration = Duration::from_secs(5);

/// What a run leaves for the next one.
#[derive(Default)]
struct Kept {
    /// To the app's own thread: one that doesn't read, as in a debugger,
    /// holds up nobody else.
    app: Option<Sender<String>>,
    /// The number of the connection that counts: the newest.
    run: usize,
    /// Its app is still heard.
    heard: Option<Arc<AtomicBool>>,
    state: Option<Value>,
    place: Option<Value>,
    /// The last order of each kind in [`LASTING`].
    lasting: Vec<Value>,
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
        let what = message.text("do");
        if LASTING.contains(&what) {
            kept.lasting.retain(|m| m.text("do") != what);
            kept.lasting.push(message.clone());
        }
        if let Some(app) = &kept.app {
            if app.send(message.to_string()).is_err() {
                kept.app = None;
            }
        }
    }

    /// The next run starts afresh.
    pub fn forget(&self) {
        let mut kept = self.kept();
        (kept.state, kept.place) = (None, None);
    }

    /// The app ended: hears what it said last, and nothing after that.
    pub fn hang_up(&self) {
        let end = Instant::now() + REST;
        let heard = self.kept().heard.take();
        while heard.as_ref().is_some_and(|h| h.load(Relaxed)) && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(2));
        }
        let mut kept = self.kept();
        kept.run += 1;
        kept.app = None;
    }

    pub fn has_state(&self) -> bool {
        self.kept().state.is_some()
    }

    /// The window's size when the app was last seen, as `RUVI_WINDOW_SIZE`.
    pub fn window_size(&self) -> Option<String> {
        let [w, h] = self.size()?;
        Some(format!("{w:.0}x{h:.0}"))
    }

    fn size(&self) -> Option<[f64; 2]> {
        let kept = self.kept();
        let size = kept.place.as_ref()?.get("size")?.items();
        let [w, h] = size else { return None };
        Some([w.as_f64()?, h.as_f64()?])
    }

    /// A message from the app on connection `run`: keeps what the next run
    /// needs, and gives a new run what the last one left. False if another
    /// app has taken its place.
    fn heard(&self, run: usize, m: &Value) -> bool {
        if self.kept().run != run {
            return false;
        }
        match m.text("is") {
            "hello" => {
                let (state, place, lasting) = {
                    let k = self.kept();
                    (k.state.clone(), k.place.clone(), k.lasting.clone())
                };
                lasting.iter().for_each(|m| self.send(m));
                // A window that was made smaller than the app allows.
                let min = m.get("min").map_or(&[][..], Value::items);
                let min = |i: usize| min.get(i).and_then(Value::as_f64).unwrap_or(0.0);
                if let Some([w, h]) = self.size().filter(|[w, h]| *w < min(0) || *h < min(1)) {
                    let size = [("do", "size".into()), ("w", w.into()), ("h", h.into())];
                    self.send(&Value::map(size));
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
        true
    }

    /// Talks to an app that connected, on threads of its own.
    fn connect(
        &self,
        from: impl Read + Send + 'static,
        mut to: impl Write + Send + 'static,
        heard: impl Fn(Value) + Send + 'static,
    ) {
        let (app, lines) = channel::<String>();
        std::thread::spawn(move || {
            for line in lines {
                if writeln!(to, "{line}").and_then(|()| to.flush()).is_err() {
                    break;
                }
            }
        });
        let open = Arc::new(AtomicBool::new(true));
        let run = {
            let mut kept = self.kept();
            kept.run += 1;
            (kept.app, kept.heard) = (Some(app), Some(open.clone()));
            kept.run
        };
        let line = self.clone();
        std::thread::spawn(move || {
            read(from, |m| {
                let new = line.heard(run, &m);
                if new {
                    heard(m);
                }
                new
            });
            open.store(false, Relaxed);
        });
    }
}

/// Listens until dropped.
pub struct Socket {
    /// What to connect to: `RUVI_DEV`.
    address: String,
    /// The folder of the socket, to take away.
    dir: Option<PathBuf>,
}

impl Socket {
    /// Listens, and calls `heard` with each message from an app.
    pub fn open(
        line: Line,
        heard: impl Fn(Value) + Send + Clone + 'static,
    ) -> std::io::Result<Self> {
        #[cfg(unix)]
        return Self::file(line, heard);
        #[cfg(not(unix))]
        Self::port(line, heard)
    }

    #[cfg(unix)]
    fn file(line: Line, heard: impl Fn(Value) + Send + Clone + 'static) -> std::io::Result<Self> {
        use std::os::unix::fs::DirBuilderExt;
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
        let path = dir.join("app");
        let socket = Self {
            address: path.to_string_lossy().into_owned(),
            dir: Some(dir),
        };
        let listener = std::os::unix::net::UnixListener::bind(path)?;
        std::thread::spawn(move || {
            for app in listener.incoming().map_while(Result::ok) {
                let Ok(write) = app.try_clone() else { continue };
                line.connect(app, write, heard.clone());
            }
        });
        Ok(socket)
    }

    /// Listens on a port, for systems without sockets that are files.
    pub fn port(
        line: Line,
        heard: impl Fn(Value) + Send + Clone + 'static,
    ) -> std::io::Result<Self> {
        let listener = TcpListener::bind(("127.0.0.1", 0))?;
        let secret = secret();
        let address = format!("tcp:{}:{secret}", listener.local_addr()?.port());
        std::thread::spawn(move || {
            for app in listener.incoming().map_while(Result::ok) {
                let (line, heard, secret) = (line.clone(), heard.clone(), secret.clone());
                std::thread::spawn(move || {
                    if let Ok((from, to)) = welcome(app, &secret) {
                        line.connect(from, to, heard);
                    }
                });
            }
        });
        Ok(Self { address, dir: None })
    }

    /// What `RUVI_DEV` is set to for the app.
    pub fn address(&self) -> &str {
        &self.address
    }
}

/// Lets a program in that says the secret first.
fn welcome(app: TcpStream, secret: &str) -> std::io::Result<(BufReader<TcpStream>, TcpStream)> {
    app.set_nodelay(true)?;
    app.set_read_timeout(Some(PATIENCE))?;
    let to = app.try_clone()?;
    let mut from = BufReader::new(app);
    let mut said = String::new();
    from.by_ref()
        .take(secret.len() as u64 + 2)
        .read_line(&mut said)?;
    if said.trim_end() != secret {
        return Err(std::io::ErrorKind::PermissionDenied.into());
    }
    from.get_ref().set_read_timeout(None)?;
    Ok((from, to))
}

/// 128 bits nobody can guess: the keys the standard library gives its maps
/// come from the system's random numbers.
fn secret() -> String {
    use std::hash::{BuildHasher, Hasher, RandomState};
    let part = || {
        // Another thread, for keys that don't follow from the first.
        let new = || RandomState::new().build_hasher().finish();
        std::thread::spawn(new).join().unwrap_or_default()
    };
    format!("{:016x}{:016x}", part(), part())
}

impl Drop for Socket {
    fn drop(&mut self) {
        if let Some(dir) = &self.dir {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}
