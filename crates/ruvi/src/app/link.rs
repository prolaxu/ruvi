//! The connection to `ruvi dev`, which started the app with a socket in
//! `RUVI_DEV`. Messages are JSON, one a line: what the app says has an `is`,
//! what it is asked has a `do`. Debug builds only.

use super::{Control, Event, View};
use crate::dev::{Issue, Value};
use crate::engine::{Engine, Fonts};
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};

/// How long the UI is still before it is looked over.
const SETTLED: Duration = Duration::from_millis(400);
/// The most changes shown for one event.
const CHANGES: usize = 12;

pub(super) struct Link {
    out: Sender<String>,
    inbox: Receiver<Value>,
    /// The state as last sent.
    state: Value,
    place: Value,
    issues: Option<Vec<Issue>>,
    /// When to look the UI over.
    due: Option<Instant>,
    /// The next click picks an element instead of using it.
    picking: bool,
    /// The slowest frame since the last report: laying out, drawing.
    slowest: (Duration, Duration),
    frames: usize,
    /// Each of them: laying out, drawing.
    times: Vec<(Duration, Duration)>,
    /// Timers and moves of the pointer aren't looked into before this:
    /// comparing a big state may take longer than what they do.
    next: Instant,
    /// Some weren't.
    behind: bool,
    /// Timers are stopped.
    frozen: bool,
}

impl Link {
    /// Connects, if the app was started by `ruvi dev`. `wake` is called when
    /// a message comes in.
    #[cfg(unix)]
    pub fn open(wake: impl Fn() + Send + 'static) -> Option<Self> {
        use std::io::{BufRead, BufReader, Write};
        use std::sync::mpsc::channel;

        if !cfg!(debug_assertions) {
            return None;
        }
        let path = std::env::var_os("RUVI_DEV")?;
        let stream = std::os::unix::net::UnixStream::connect(&path);
        let stream = stream
            .map_err(|e| eprintln!("ruvi: can't reach ruvi dev: {e}"))
            .ok()?;
        let mut write = stream.try_clone().ok()?;
        let (out, lines) = channel::<String>();
        std::thread::spawn(move || {
            for line in lines {
                if writeln!(write, "{line}").is_err() {
                    break;
                }
            }
        });
        let (into, inbox) = channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stream).lines().map_while(Result::ok) {
                let Some(message) = Value::parse(&line) else {
                    continue;
                };
                if message.text("do") == "rules" {
                    // For requests, which other threads make.
                    crate::dev::set_rules(message.get("rules").cloned().unwrap_or_default());
                    continue;
                }
                if into.send(message).is_err() {
                    break;
                }
                wake();
            }
        });
        crate::dev::connect(out.clone());
        Some(Self::new(out, inbox))
    }

    #[cfg(not(unix))]
    pub fn open(_wake: impl Fn() + Send + 'static) -> Option<Self> {
        None
    }

    #[cfg(unix)]
    fn new(out: Sender<String>, inbox: Receiver<Value>) -> Self {
        Self {
            out,
            inbox,
            state: Value::Null,
            place: Value::Null,
            issues: None,
            due: None,
            picking: false,
            slowest: Default::default(),
            frames: 0,
            times: Vec::new(),
            next: Instant::now(),
            behind: false,
            frozen: false,
        }
    }

    fn say<const N: usize>(&self, fields: [(&str, Value); N]) {
        let _ = self.out.send(Value::map(fields).to_string());
    }

    /// The app is up.
    pub fn hello<V: View>(&mut self, engine: &Engine<V>) {
        let Some(info) = engine.view.dev() else {
            return;
        };
        self.say([
            ("is", "hello".into()),
            ("root", info.root.into()),
            ("source", info.source.into()),
            ("pid", std::process::id().into()),
        ]);
        self.changed(engine, "start", "", Duration::ZERO);
    }

    /// Does what `ruvi dev` asked for since the last time.
    pub fn answer<V: View>(&mut self, engine: &mut Engine<V>, fonts: &mut dyn Fonts) {
        while let Ok(m) = self.inbox.try_recv() {
            self.answer_one(&m, engine, fonts);
        }
    }

    /// Waits for a message, for an app without a window. False when
    /// `ruvi dev` is gone.
    pub fn wait<V: View>(&mut self, engine: &mut Engine<V>, fonts: &mut dyn Fonts) -> bool {
        let Ok(m) = self.inbox.recv() else {
            return false;
        };
        self.answer_one(&m, engine, fonts);
        true
    }

    fn answer_one<V: View>(&mut self, m: &Value, engine: &mut Engine<V>, fonts: &mut dyn Fonts) {
        match m.text("do") {
            // After a restart: the state from before.
            "load" => {
                if let Some(state) = m.get("state") {
                    engine.view.dev_load(state);
                    engine.sync();
                }
                if let Some(place) = m.get("place") {
                    engine.load_place(place, fonts);
                }
                let what = match m.text("what") {
                    "" => "state kept",
                    what => what,
                };
                self.changed(engine, what, "", Duration::ZERO);
            }
            "set" => {
                let mut state = engine.view.dev_save();
                let (path, to) = (m.text("path"), m.get("value").cloned());
                let place = state.at_mut(path);
                if let (Some(place), Some(to)) = (place, to) {
                    *place = to;
                    engine.view.dev_load(&state);
                    engine.sync();
                    self.changed(engine, "set in ruvi dev", "", Duration::ZERO);
                }
            }
            "elements" => self.say([("is", "elements".into()), ("all", engine.elements(fonts))]),
            "pick" => {
                self.picking = m.get("on") != Some(&Value::Bool(false));
                engine.outline(0);
            }
            "freeze" => self.frozen = m.get("on") == Some(&Value::Bool(true)),
            "outline" => engine.outline(m.num("n") as usize),
            "check" => {
                let all = check(engine, fonts);
                self.say([("is", "checked".into()), ("issues", Value::List(all))]);
            }
            _ => {}
        }
    }

    /// Ctrl+Shift+C: pick an element with the pointer.
    pub fn toggle_picking<V: View>(&mut self, engine: &mut Engine<V>) {
        self.picking = !self.picking;
        engine.outline(0);
        self.say([("is", "picking".into()), ("on", self.picking.into())]);
    }

    pub fn picking(&self) -> bool {
        self.picking
    }

    /// While picking, the pointer outlines what it is over.
    pub fn point<V: View>(&self, engine: &mut Engine<V>, at: (f32, f32), fonts: &mut dyn Fonts) {
        engine.set_cursor(at);
        let n = engine.element_at(at, fonts);
        engine.outline(n);
    }

    /// The click that picks. The outline stays.
    pub fn pick<V: View>(&mut self, engine: &mut Engine<V>, fonts: &mut dyn Fonts) {
        self.picking = false;
        let n = engine.element_at(engine.cursor(), fonts);
        self.say([
            ("is", "elements".into()),
            ("all", engine.elements(fonts)),
            ("picked", n.into()),
        ]);
    }

    /// Whether `ruvi dev` stopped the app's timers.
    pub fn frozen(&self) -> bool {
        self.frozen
    }

    /// Before something worth a line happens: what timers changed until now
    /// isn't its doing.
    pub fn catch_up<V: View>(&mut self, engine: &Engine<V>) {
        if std::mem::take(&mut self.behind) {
            let state = engine.view.dev_save();
            if state != self.state {
                self.say([("is", "state".into()), ("state", state.clone())]);
                self.state = state;
            }
        }
    }

    /// Something happened that took `took`: logs it with what it changed, and
    /// the line of a `test` that does it. A `what` that starts with `~` is
    /// only logged if it changed something.
    pub fn changed<V: View>(&mut self, engine: &Engine<V>, what: &str, test: &str, took: Duration) {
        let now = Instant::now();
        if what.starts_with('~') && now < self.next {
            self.behind = true;
            return;
        }
        let state = engine.view.dev_save();
        self.behind = false;
        self.next = now + (now.elapsed() * 20).min(Duration::from_secs(1));
        let same = state == self.state;
        let what = match what.strip_prefix('~') {
            Some(_) if same => return,
            Some(what) => what,
            None => what,
        };
        if same && what.is_empty() {
            return;
        }
        let mut changes = Vec::new();
        if self.state != Value::Null {
            differences(&self.state, &state, String::new(), &mut changes);
        }
        let more = changes.len().saturating_sub(CHANGES);
        changes.truncate(CHANGES);
        self.say([
            ("is", "event".into()),
            ("what", what.into()),
            ("ms", (took.as_secs_f64() * 1000.0).into()),
            ("changes", changes.into()),
            ("more", more.into()),
            ("test", test.into()),
        ]);
        if !same {
            self.say([("is", "state".into()), ("state", state.clone())]);
            self.state = state;
        }
    }

    /// A frame took `layout` to make and `draw` to draw.
    pub fn drew(&mut self, now: Instant, layout: Duration, draw: Duration) {
        self.frames += 1;
        if self.times.len() < 240 {
            self.times.push((layout, draw));
        }
        self.slowest = (self.slowest.0.max(layout), self.slowest.1.max(draw));
        self.due.get_or_insert(now + SETTLED);
    }

    /// Looks the UI over when it has been still for a moment. Returns when to
    /// call it again.
    pub fn look<V: View>(
        &mut self,
        engine: &mut Engine<V>,
        fonts: &mut dyn Fonts,
        now: Instant,
    ) -> Option<Instant> {
        let due = self.due?;
        if now < due {
            return Some(due);
        }
        self.due = None;
        self.catch_up(engine);
        let ms = |d: Duration| Value::from(d.as_secs_f64() * 1000.0);
        let times = std::mem::take(&mut self.times).into_iter();
        let times = times
            .map(|(l, d)| Value::List(vec![ms(l), ms(d)]))
            .collect();
        self.say([
            ("is", "frames".into()),
            ("count", self.frames.into()),
            ("layout", ms(self.slowest.0)),
            ("draw", ms(self.slowest.1)),
            ("times", Value::List(times)),
        ]);
        (self.frames, self.slowest) = Default::default();
        let place = engine.save_place();
        if place != self.place {
            self.say([("is", "place".into()), ("place", place.clone())]);
            self.place = place;
        }
        let issues = engine.issues(fonts);
        if self.issues.as_ref() != Some(&issues) {
            let all = issues.iter().map(Issue::save).collect();
            self.say([("is", "issues".into()), ("issues", Value::List(all))]);
            self.issues = Some(issues);
        }
        None
    }
}

/// The problems at each width worth trying, each with its `width`.
fn check<V: View>(engine: &mut Engine<V>, fonts: &mut dyn Fonts) -> Vec<Value> {
    let (w, h) = engine.size();
    let widths = engine.view.dev().map_or(vec![w], |d| d.widths(w));
    let mut seen: Vec<(&str, usize)> = Vec::new();
    let mut out = Vec::new();
    for width in widths {
        engine.resize(width, h);
        settle(engine, fonts);
        for i in engine.issues(fonts) {
            if i.origin != 0 && seen.contains(&(i.kind, i.origin)) {
                continue;
            }
            seen.push((i.kind, i.origin));
            if let Value::Map(mut m) = i.save() {
                m.push(("width".into(), width.into()));
                out.push(Value::Map(m));
            }
        }
    }
    engine.resize(w, h);
    out
}

/// Frames until nothing moves.
fn settle<V: View>(engine: &mut Engine<V>, fonts: &mut dyn Fonts) {
    for _ in 0..10 {
        if !engine.frame(0.5, fonts) {
            break;
        }
    }
}

/// The app without a window, for `ruvi check`: it only does what it is
/// asked.
pub(super) fn headless<V: View>(
    mut engine: Engine<V>,
    handler: &mut dyn FnMut(&mut V, Event<'_>, &mut Control),
) {
    let Some(mut link) = Link::open(|| {}) else {
        eprintln!("ruvi: RUVI_DEV_HEADLESS is for ruvi dev, in a debug build");
        return;
    };
    let mut fonts = crate::render::fonts();
    engine.deliver(Event::Start, handler);
    settle(&mut engine, &mut fonts);
    link.hello(&engine);
    while link.wait(&mut engine, &mut fonts) {
        settle(&mut engine, &mut fonts);
    }
}

/// `path: old → new`, for everything that differs.
fn differences(a: &Value, b: &Value, path: String, out: &mut Vec<String>) {
    let inner = |key: &str| match path.is_empty() {
        true => key.to_string(),
        false => format!("{path}.{key}"),
    };
    match (a, b) {
        (a, b) if a == b => {}
        (Value::Map(x), Value::Map(_)) => {
            for (k, v) in x {
                differences(v, b.get(k).unwrap_or(&Value::Null), inner(k), out);
            }
        }
        (Value::List(x), Value::List(y)) => {
            if x.len() != y.len() {
                out.push(format!("{path}: {} → {} items", x.len(), y.len()));
                return;
            }
            for (i, (x, y)) in x.iter().zip(y).enumerate() {
                differences(x, y, inner(&i.to_string()), out);
            }
        }
        (a, b) => {
            let short = |v: &Value| crate::clip(&v.to_string(), 40);
            out.push(format!("{path}: {} → {}", short(a), short(b)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_what_changed() {
        let v = |s: &str| Value::parse(s).expect("JSON");
        let mut out = Vec::new();
        let a = v(r#"{"a":{"n":1,"s":"x","l":[1,2],"m":[1]}}"#);
        let b = v(r#"{"a":{"n":2,"s":"x","l":[1,3],"m":[]}}"#);
        differences(&a, &b, String::new(), &mut out);
        assert_eq!(out, ["a.n: 1 → 2", "a.l.1: 2 → 3", "a.m: 1 → 0 items"]);
    }
}
