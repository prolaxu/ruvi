//! The connection to `ruvi dev`, which started the app with a socket in
//! `RUVI_DEV`. Messages are JSON, one a line: what the app says has an `is`,
//! what it is asked has a `do`. Debug builds only.
//
// In a release build a `Link` can't exist, so none of it is ever run.
#![cfg_attr(not(debug_assertions), allow(dead_code, unused_imports))]

use super::{Control, Event, View};
use crate::clock::Instant;
use crate::dev::{Issue, Value};
use crate::engine::{Engine, Fonts};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, Sender, TryRecvError};
use std::sync::Arc;
use std::time::Duration;

/// How long the UI is still before it is looked over.
const SETTLED: Duration = Duration::from_millis(400);
/// The most changes shown for one event.
const CHANGES: usize = 12;
/// With more bytes than this on their way, `ruvi dev` doesn't keep up: what
/// can wait does, so they don't fill the memory.
const BUSY: usize = 32 * 1024 * 1024;

/// A frame, for the graph.
struct Drawn {
    layout: Duration,
    draw: Duration,
    /// What it was drawn for.
    cause: String,
}

pub(super) struct Link {
    out: Sender<String>,
    /// How many bytes were sent that `ruvi dev` didn't take yet.
    waiting: Arc<AtomicUsize>,
    inbox: Receiver<Value>,
    /// `ruvi dev` is gone.
    alone: bool,
    /// The state as last sent.
    state: Value,
    /// The elements as last sent.
    elements: Value,
    place: Value,
    issues: Option<Vec<Issue>>,
    /// When to look the UI over.
    due: Option<Instant>,
    /// How long that is put off: longer when it takes long.
    rest: Duration,
    /// The next click picks an element instead of using it.
    picking: bool,
    /// The slowest frame since the last report: laying out, drawing.
    slowest: (Duration, Duration),
    frames: usize,
    times: Vec<Drawn>,
    /// What happened since the last frame.
    cause: String,
    /// Timers and moves of the pointer aren't looked into before this:
    /// comparing a big state may take longer than what they do.
    next: Instant,
    /// Some weren't.
    behind: bool,
    /// Timers are stopped.
    frozen: bool,
    /// How fast animations go.
    speed: f32,
    /// The size the window should get.
    size: Option<(f32, f32)>,
    #[cfg(not(debug_assertions))]
    never: std::convert::Infallible,
}

impl Link {
    #[cfg(not(debug_assertions))]
    pub fn open(_wake: impl Fn() + Send + 'static) -> Option<Self> {
        None
    }

    /// Connects, if the app was started by `ruvi dev`. `wake` is called when
    /// a message comes in, and when `ruvi dev` is gone.
    #[cfg(debug_assertions)]
    pub fn open(wake: impl Fn() + Send + 'static) -> Option<Self> {
        use std::sync::mpsc::channel;

        let address = std::env::var("RUVI_DEV").ok()?;
        let (from, mut write) = crate::dev::dial(&address)
            .map_err(|e| eprintln!("ruvi: can't reach ruvi dev: {e}"))
            .ok()?;
        let (out, lines) = channel::<String>();
        let waiting = Arc::new(AtomicUsize::new(0));
        let left = waiting.clone();
        std::thread::spawn(move || {
            for line in lines {
                let sent = writeln!(write, "{line}");
                // What libraries send isn't counted, so there may be less. Only
                // this thread takes away, and `say` sets it to 0 only once this
                // has ended: it can't get less in between.
                left.fetch_sub(line.len().min(left.load(Relaxed)), Relaxed);
                if sent.is_err() {
                    break;
                }
            }
        });
        let (into, inbox) = channel();
        std::thread::spawn(move || {
            crate::dev::read(from, |message| {
                if message.text("do") == "rules" {
                    // For requests, which other threads make.
                    crate::dev::set_rules(message.get("rules").cloned().unwrap_or_default());
                    return true;
                }
                let sent = into.send(message).is_ok();
                wake();
                sent
            });
            drop(into);
            wake();
        });
        crate::dev::connect(out.clone());
        Some(Self::new(out, waiting, inbox))
    }

    #[cfg(debug_assertions)]
    fn new(out: Sender<String>, waiting: Arc<AtomicUsize>, inbox: Receiver<Value>) -> Self {
        Self {
            out,
            waiting,
            inbox,
            alone: false,
            state: Value::Null,
            elements: Value::Null,
            place: Value::Null,
            issues: None,
            due: None,
            rest: SETTLED,
            picking: false,
            slowest: Default::default(),
            frames: 0,
            times: Vec::new(),
            cause: String::new(),
            next: Instant::now(),
            behind: false,
            frozen: false,
            speed: 1.0,
            size: None,
        }
    }

    fn say<const N: usize>(&self, fields: [(&str, Value); N]) {
        let line = Value::map(fields).to_string();
        self.waiting.fetch_add(line.len(), Relaxed);
        if self.out.send(line).is_err() {
            self.waiting.store(0, Relaxed);
        }
    }

    /// `ruvi dev` doesn't keep up with what it is told, or is gone.
    fn busy(&self) -> bool {
        self.alone || self.waiting.load(Relaxed) > BUSY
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
            ("min", vec![info.min_size.0, info.min_size.1].into()),
        ]);
        self.changed(engine, "start", "", Duration::ZERO);
    }

    /// Does what `ruvi dev` asked for since the last time.
    pub fn answer<V: View>(&mut self, engine: &mut Engine<V>, fonts: &mut dyn Fonts) {
        loop {
            match self.inbox.try_recv() {
                Ok(m) => self.answer_one(&m, engine, fonts),
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => return self.left(engine),
            }
        }
    }

    /// `ruvi dev` is gone: the app goes on as if it had never been there.
    fn left<V: View>(&mut self, engine: &mut Engine<V>) {
        if std::mem::replace(&mut self.alone, true) {
            return;
        }
        (self.frozen, self.picking, self.speed) = (false, false, 1.0);
        crate::theme::force(None);
        engine.outline(0);
        engine.show_outlines(false);
        engine.show_changes(false);
    }

    /// Waits for a message, for an app without a window. `None` when
    /// `ruvi dev` is gone.
    fn wait(&mut self) -> Option<Value> {
        self.inbox.recv().ok()
    }

    fn answer_one<V: View>(&mut self, m: &Value, engine: &mut Engine<V>, fonts: &mut dyn Fonts) {
        self.cause = "ruvi dev".into();
        let on = m.get("on") == Some(&Value::Bool(true));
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
            "elements" => {
                if self.busy() {
                    return;
                }
                let all = engine.elements(fonts);
                // Asked for after every frame; most change nothing here.
                if all != self.elements || m.get("again").is_some() {
                    self.say([("is", "elements".into()), ("all", all.clone())]);
                    self.elements = all;
                }
            }
            "pick" => {
                self.picking = m.get("on") != Some(&Value::Bool(false));
                engine.outline(0);
            }
            "freeze" => self.frozen = on,
            "outline" => engine.outline(m.num("n") as usize),
            "peek" => engine.peek(m.num("n") as usize),
            "outlines" => engine.show_outlines(on),
            "changes" => engine.show_changes(on),
            "speed" => {
                let speed = m.num("to") as f32;
                self.speed = if speed > 0.0 { speed.min(1.0) } else { 1.0 };
            }
            "mode" => {
                crate::theme::force(m.text("to").parse().ok());
                engine.retheme();
            }
            "size" => {
                let side = |key| (m.num(key) as f32).clamp(100.0, 8_000.0);
                let (now, w) = (engine.size(), side("w"));
                let h = if m.num("h") > 0.0 { side("h") } else { now.1 };
                self.size = Some((w, h));
            }
            "check" => {
                let all = check(engine, fonts);
                self.say([("is", "checked".into()), ("issues", Value::List(all))]);
            }
            _ => {}
        }
    }

    /// The size the window was asked to get, once.
    pub fn take_size(&mut self) -> Option<(f32, f32)> {
        self.size.take()
    }

    /// How fast animations go: 1, or less for slow motion.
    pub fn speed(&self) -> f32 {
        self.speed
    }

    /// Ctrl+Shift+C: pick an element with the pointer.
    pub fn toggle_picking<V: View>(&mut self, engine: &mut Engine<V>) {
        // Without anyone to show it to, the clicks stay the app's.
        self.picking = !self.picking && !self.alone;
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
        self.elements = engine.elements(fonts);
        self.say([
            ("is", "elements".into()),
            ("all", self.elements.clone()),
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
        if self.behind && !self.busy() {
            self.behind = false;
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
        self.cause = what.trim_start_matches('~').into();
        let named = engine.take_named();
        if self.busy() || what.starts_with('~') && now < self.next {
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
            ("n", named.into()),
        ]);
        if !same {
            self.say([("is", "state".into()), ("state", state.clone())]);
            self.state = state;
        }
    }

    /// A frame took `layout` to make and `draw` to draw.
    pub fn drew(&mut self, now: Instant, layout: Duration, draw: Duration) {
        if self.alone {
            return;
        }
        self.frames += 1;
        let cause = std::mem::take(&mut self.cause);
        if self.times.len() < 240 {
            self.times.push(Drawn {
                layout,
                draw,
                cause,
            });
        }
        self.slowest = (self.slowest.0.max(layout), self.slowest.1.max(draw));
        self.due.get_or_insert(now + self.rest);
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
        if engine.clear_changes() {
            self.cause = "the marks of the last one going".into();
        }
        if self.busy() {
            // Again, once it has caught up.
            self.due = (!self.alone).then(|| now + Duration::from_secs(1));
            return self.due;
        }
        self.catch_up(engine);
        let ms = |d: Duration| Value::from(d.as_secs_f64() * 1000.0);
        let times = std::mem::take(&mut self.times).into_iter();
        let times = times
            .map(|t| Value::List(vec![ms(t.layout), ms(t.draw), t.cause.into()]))
            .collect();
        let shown = |b: &&crate::BoxInstance| b.rect[2] > 0.0 && b.rect[3] > 0.0;
        let labels = |t: &&crate::TextLabel| t.y > -1.0e6 && !t.text.is_empty();
        let count = |all: usize, shown: usize| Value::from(vec![shown, all]);
        let (boxes, texts) = (&engine.frame.boxes, &engine.frame.texts);
        self.say([
            ("is", "frames".into()),
            ("count", self.frames.into()),
            ("layout", ms(self.slowest.0)),
            ("draw", ms(self.slowest.1)),
            ("times", Value::List(times)),
            ("size", vec![engine.size().0, engine.size().1].into()),
            (
                "boxes",
                count(boxes.len(), boxes.iter().filter(shown).count()),
            ),
            (
                "texts",
                count(texts.len(), texts.iter().filter(labels).count()),
            ),
            ("marks", engine.frame.outlines.len().into()),
            ("memory", memory().map_or(Value::Null, Value::from)),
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
        // While something moves this is done over and over: at most a tenth
        // of the time goes to it.
        self.rest = (now.elapsed() * 10).clamp(SETTLED, Duration::from_secs(5));
        None
    }
}

/// How much memory the app takes, in bytes, where that is easy to tell.
fn memory() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find_map(|l| l.strip_prefix("VmRSS:"))?;
    let kb: u64 = line.trim().strip_suffix("kB")?.trim().parse().ok()?;
    Some(kb * 1024)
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

/// The app without a window, for `ruvi check` and tests: it only does what it
/// is asked, which can be to click on a text or to save a picture.
pub(super) fn headless<V: View>(
    config: &crate::WindowConfig,
    mut engine: Engine<V>,
    handler: &mut dyn FnMut(&mut V, Event<'_>, &mut Control),
) {
    let Some(mut link) = Link::open(|| {}) else {
        eprintln!("ruvi: RUVI_DEV_HEADLESS is for ruvi dev, in a debug build");
        return;
    };
    let mut fonts = crate::render::fonts(engine.meta().theme);
    engine.deliver(Event::Start, handler);
    settle(&mut engine, &mut fonts);
    link.hello(&engine);
    let mut first = true;
    loop {
        let began = Instant::now();
        // As in a window, being asked something isn't a reason to draw: the
        // tools ask again after every frame.
        if std::mem::take(&mut first) || engine.redraw {
            settle(&mut engine, &mut fonts);
            link.drew(began, began.elapsed(), Duration::ZERO);
        }
        link.look(&mut engine, &mut fonts, began + Duration::from_secs(60));
        if engine.redraw {
            // Marks to take away.
            continue;
        }
        let Some(m) = link.wait() else { return };
        match m.text("do") {
            "click" => click(m.text("text"), &mut link, &mut engine, &mut fonts, handler),
            "picture" => {
                let done = picture(config, &mut engine, m.text("to"));
                let error = done.map_or_else(|e| e.to_string(), |()| String::new());
                link.say([("is", "pictured".into()), ("error", error.into())]);
            }
            _ => link.answer_one(&m, &mut engine, &mut fonts),
        }
        if let Some((w, h)) = link.take_size() {
            engine.resize(w, h);
        }
    }
}

/// Saves what is on screen, with what the tools outline.
fn picture<V: View>(
    config: &crate::WindowConfig,
    engine: &mut Engine<V>,
    path: &str,
) -> Result<(), crate::Error> {
    let mut r = crate::render::Renderer::offscreen(engine.size(), 1.0)?;
    super::snapshot::shoot(&mut r, config, engine, path.as_ref())
}

/// Clicks on the first label that says `text`, as the pointer would.
fn click<V: View>(
    text: &str,
    link: &mut Link,
    engine: &mut Engine<V>,
    fonts: &mut dyn Fonts,
    handler: &mut dyn FnMut(&mut V, Event<'_>, &mut Control),
) {
    let Some(&i) = engine.labels(Some(text)).first() else {
        return;
    };
    let t = &engine.frame.texts[i];
    let at = (t.x + t.size * 0.3, t.y + t.size * 0.6);
    let moved = engine.pointer_moved(at, Instant::now(), fonts);
    if link.picking() {
        link.point(engine, at, fonts);
        return link.pick(engine, fonts);
    }
    if let Some(e) = moved {
        engine.deliver(e, handler);
    }
    let what = format!("click {}", engine.described(at, fonts));
    let test = engine.click_in_a_test(at, "click");
    let began = Instant::now();
    engine.pointer_pressed(began, fonts);
    if let Some(e) = engine.pointer_released(began) {
        engine.deliver(e, handler);
    }
    link.changed(engine, &what, &test, began.elapsed());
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
