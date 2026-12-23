//! What the tools window shows, all of it from the messages of the runner,
//! and the actions that send orders back.

use crate::rows::{self, Element};
use crate::runner::{Message, Order};
use crate::edit;
use ruvi::color::hex;
use ruvi::dev::Value;
use ruvi::Color;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;

const OK: Color = hex("#34d399");
const BUSY: Color = hex("#38bdf8");
const BAD: Color = hex("#f87171");
const WARN: Color = hex("#fbbf24");
const QUIET: Color = hex("#9ca7c1");

/// The most events, requests and lines kept.
const KEPT: usize = 500;
/// Characters in one line of output.
const WIDTH: usize = 120;
/// An action slower than this drops a frame.
const SLOW: f64 = 16.0;
/// The most moments that can be gone back to.
const MOMENTS: usize = 60;
/// Frames in the graph, its height, and the milliseconds that is.
const FRAMES: usize = 240;
const GRAPH: f32 = 160.0;
const GRAPH_MS: f32 = 33.3;

#[derive(ruvi::Store)]
pub struct Tools {
    /// The app's name, and how it is going.
    #[ruvi(default = "app")]
    pub app: String,
    #[ruvi(default = "Starting")]
    pub status: String,
    #[ruvi(default = BUSY)]
    pub light: Color,
    pub frames: String,
    #[ruvi(default = "elements")]
    pub tab: String,

    pub elements: Vec<Row>,
    pub find: String,
    /// List what is inside built-in components.
    pub inside: bool,
    pub picking: bool,
    /// The element picked, 0 for none.
    pub picked: usize,
    pub tag: String,
    /// The file it is in, and where: `ui/app.rui:12:5`.
    pub place: String,
    pub size: String,
    pub looks: String,
    pub written: String,
    pub classes: String,
    pub can_edit: bool,
    pub edit_note: String,
    pub edit_bad: bool,

    pub fields: Vec<Row>,
    pub find_field: String,
    pub field: String,
    pub field_kind: String,
    pub value: String,
    pub value_note: String,

    pub events: Vec<Row>,
    /// The app's timers are stopped, to look at a moment.
    pub stopped: bool,
    pub moment: String,
    pub test_note: String,

    /// The last frames, oldest first.
    #[ruvi(max = 240)]
    pub bars: Vec<Bar>,
    pub typical: String,
    pub slowest: String,
    pub late: usize,
    /// What took longest, by what it was.
    #[ruvi(max = 100)]
    pub work: Vec<Row>,

    pub issues: Vec<Row>,
    pub problems: usize,
    pub hints: usize,

    pub requests: Vec<Row>,
    /// The request picked: its number, 0 for none.
    pub request: usize,
    pub request_title: String,
    pub request_text: Vec<Row>,
    pub answer_status: String,
    pub answer_body: String,
    pub rules: Vec<Row>,

    pub output: Vec<Row>,

    #[ruvi(skip)]
    inbox: ruvi::Background<Message>,
    #[ruvi(skip)]
    orders: Option<Sender<Order>>,
    #[ruvi(skip)]
    known: Known,
}

/// A line of any of the lists.
#[derive(ruvi::Item)]
pub struct Row {
    /// What a click on it is about.
    pub id: usize,
    pub path: String,
    pub indent: f32,
    pub name: String,
    pub text: String,
    pub note: String,
    #[ruvi(default = QUIET)]
    pub color: Color,
    pub picked: bool,
}

/// A frame: how high its two parts are in the graph, in pixels.
#[derive(ruvi::Item)]
pub struct Bar {
    pub x: f32,
    pub layout_top: f32,
    pub layout: f32,
    pub draw_top: f32,
    pub draw: f32,
    pub late: bool,
}

/// What the lists are made from.
#[derive(Default)]
struct Known {
    root: PathBuf,
    elements: Vec<Element>,
    state: Value,
    requests: Vec<Request>,
    rules: Vec<Value>,
    /// The number of the newest event, what it was, and how many rows and
    /// how many times it has.
    event: usize,
    last: String,
    last_rows: usize,
    last_times: usize,
    /// The state after an event, by its number, and the steps up to there.
    moments: Vec<(usize, Value, usize)>,
    /// The lines of a test that does what was done.
    steps: Vec<String>,
    frames: Vec<(f32, f32)>,
    work: Vec<Work>,
}

/// Everything of one kind that happened.
struct Work {
    what: String,
    times: usize,
    total: f64,
    worst: f64,
}

#[derive(Default)]
struct Request {
    id: usize,
    method: String,
    url: String,
    sent: Value,
    answer: Option<Value>,
}

impl Tools {
    /// Sends orders to `orders` from now on; returns where messages go.
    pub fn connect(&mut self, orders: Sender<Order>) -> ruvi::Sender<Message> {
        self.orders = Some(orders);
        self.inbox.sender()
    }

    pub fn on_background(&mut self) {
        while let Some(m) = self.inbox.take() {
            self.heard(m);
        }
    }

    fn order(&self, o: Order) {
        if let Some(orders) = &self.orders {
            let _ = orders.send(o);
        }
    }

    fn tell<const N: usize>(&self, m: [(&str, Value); N]) {
        self.order(Order::Tell(Value::map(m)));
    }

    /// Takes one message.
    pub fn heard(&mut self, m: Message) {
        match m {
            Message::Status(s) => {
                self.light = if s.starts_with("Running") { OK } else { BUSY };
                self.log("ruvi dev", &s, QUIET);
                self.status = s;
            }
            Message::Problem(s) => {
                self.light = BAD;
                self.log("ruvi dev", &s, BAD);
                self.status = s;
            }
            Message::Closed => {
                self.light = QUIET;
                self.status = "The app was closed".into();
            }
            Message::Output(line) => {
                let line = rows::plain(&line);
                let color = match line.trim_start() {
                    l if l.starts_with("error") || l.contains("panicked at") => BAD,
                    l if l.starts_with("warning") => WARN,
                    _ => QUIET,
                };
                self.log("", &line, color);
            }
            Message::App(m) => self.app_says(&m),
        }
    }

    fn log(&mut self, name: &str, text: &str, color: Color) {
        for text in rows::lines(text, WIDTH) {
            self.output.push(Row {
                name: name.into(),
                text,
                color,
                ..Row::default()
            });
        }
        let extra = self.output.len().saturating_sub(KEPT * 4);
        self.output.drain(..extra);
    }

    fn app_says(&mut self, m: &Value) {
        match m.text("is") {
            "hello" => {
                self.known.root = m.text("root").into();
                let name = Path::new(m.text("root")).file_name();
                self.app = name.map_or("app".into(), |n| n.to_string_lossy().into());
                (self.picking, self.stopped) = (false, false);
                self.moment.clear();
                self.ask_elements();
            }
            "state" => {
                self.known.state = m.get("state").cloned().unwrap_or_default();
                self.keep_moment();
                self.list_fields();
            }
            "event" => self.event(m),
            "frames" => {
                let (layout, draw) = (m.num("layout"), m.num("draw"));
                self.frames = format!("layout {layout:.1} ms, draw {draw:.1} ms");
                self.graph(m.get("times").map_or(&[][..], Value::items));
                if self.tab == "elements" {
                    self.ask_elements();
                }
            }
            "elements" => {
                self.known.elements = m.get("all").map(rows::elements).unwrap_or_default();
                if let Some(n) = m.get("picked") {
                    self.picking = false;
                    self.tab = "elements".into();
                    self.pick(n.as_f64().unwrap_or(0.0) as usize);
                }
                self.list_elements();
            }
            "picking" => self.picking = m.get("on") == Some(&Value::Bool(true)),
            "issues" => self.list_issues(m.get("issues").unwrap_or(&Value::Null)),
            "request" => {
                self.known.requests.push(Request {
                    id: m.num("id") as usize,
                    method: m.text("method").into(),
                    url: m.text("url").into(),
                    sent: m.clone(),
                    answer: None,
                });
                let extra = self.known.requests.len().saturating_sub(KEPT);
                self.known.requests.drain(..extra);
                self.list_requests();
            }
            "answer" => {
                let id = m.num("id") as usize;
                // The newest: numbers start again when the app does.
                let mut all = self.known.requests.iter_mut().rev();
                if let Some(r) = all.find(|r| r.id == id) {
                    r.answer = Some(m.clone());
                }
                self.list_requests();
            }
            _ => {}
        }
    }

    pub fn open(&mut self, tab: &str) {
        self.tab = tab.into();
        if tab == "elements" {
            self.ask_elements();
        }
    }

    pub fn build_again(&mut self) {
        self.order(Order::Again { fresh: false });
    }

    /// Runs the app again as if for the first time.
    pub fn start_fresh(&mut self) {
        self.known.steps.clear();
        self.known.moments.clear();
        self.order(Order::Again { fresh: true });
    }

    // Elements

    fn ask_elements(&self) {
        self.tell([("do", "elements".into())]);
    }

    pub fn start_picking(&mut self) {
        self.picking = !self.picking;
        self.tell([("do", "pick".into()), ("on", self.picking.into())]);
    }

    pub fn list_elements(&mut self) {
        let all = rows::tree(&self.known.elements, &self.find, self.inside);
        let list = all.into_iter().map(|(e, depth)| Row {
            id: e.n,
            indent: depth.min(24) as f32 * 14.0,
            name: format!("<{}>", e.tag),
            text: ruvi::clip(&e.text, 50),
            color: if e.shown() { BUSY } else { QUIET },
            picked: e.n == self.picked,
            ..Row::default()
        });
        self.elements = list.collect();
    }

    pub fn toggle_inside(&mut self) {
        self.list_elements();
    }

    /// Shows the element in row `i`, and outlines it in the app.
    pub fn pick_row(&mut self, i: usize) {
        self.pick(self.elements[i].id);
        self.tell([("do", "outline".into()), ("n", self.picked.into())]);
        self.list_elements();
    }

    /// Shows element `n`; one inside a built-in component stands for that,
    /// unless those are listed.
    fn pick(&mut self, mut n: usize) {
        let find = |n: usize| self.known.elements.iter().find(|e| e.n == n);
        while let Some(e) = find(n).filter(|e| e.built_in() && !self.inside) {
            n = e.up;
        }
        let Some(e) = find(n).cloned() else {
            (self.picked, self.tag) = (0, String::new());
            return;
        };
        self.picked = e.n;
        self.tag = format!("<{}>", e.tag);
        self.place = format!("{}:{}:{}", e.file, e.line, e.col);
        let [x, y, w, h] = e.rect;
        self.size = match e.shown() {
            true => format!("{w:.0} x {h:.0} at {x:.0}, {y:.0}"),
            false => "Not on screen now".into(),
        };
        self.looks = match e.looks.is_empty() {
            true => "Draws nothing itself".into(),
            false => e.looks.clone(),
        };
        self.edit_note.clear();
        self.edit_bad = false;
        self.can_edit = !e.built_in();
        let source = match self.can_edit {
            true => std::fs::read_to_string(self.known.root.join(&e.file)).unwrap_or_default(),
            false => String::new(),
        };
        let tag = source.lines().nth(e.line.saturating_sub(1)).unwrap_or("");
        self.written = ruvi::clip(tag.trim(), 160);
        self.classes = edit::classes(&source, e.line, e.col).unwrap_or_default();
    }

    /// Writes the classes to the file, if they are right. Hot reload does
    /// the rest.
    pub fn save_classes(&mut self) {
        self.edit_bad = false;
        match self.write_classes() {
            Ok(()) => self.edit_note = "Saved".into(),
            Err(e) => (self.edit_note, self.edit_bad) = (e, true),
        }
    }

    fn write_classes(&self) -> Result<(), String> {
        let mut all = self.known.elements.iter();
        let e = all.find(|e| e.n == self.picked).ok_or("Pick an element first")?;
        if e.built_in() {
            return Err("It is part of a built-in component".into());
        }
        let path = self.known.root.join(&e.file);
        let source = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
        let new = edit::with_classes(&source, e.line, e.col, &self.classes)?;
        if new == source {
            return Ok(());
        }
        ruvi_build::check_str(&new, &path.to_string_lossy()).map_err(|e| e.to_string())?;
        std::fs::write(&path, new).map_err(|e| e.to_string())
    }

    /// Opens the picked element's file in the editor.
    pub fn open_editor(&mut self) {
        let at = self.known.root.join(&self.place);
        let editor = std::env::var("RUVI_EDITOR").ok();
        let mut editors = editor.iter().map(String::as_str).chain(["cursor", "code"]);
        let opened = editors.any(|e| {
            let mut command = std::process::Command::new(e);
            command.arg("-g").arg(&at);
            // Waited for, so it doesn't stay behind as a zombie.
            command
                .spawn()
                .map(|mut c| std::thread::spawn(move || c.wait()))
                .is_ok()
        });
        if !opened {
            self.edit_note = "No editor found; set RUVI_EDITOR to one that takes -g file:line".into();
            self.edit_bad = true;
        }
    }

    // State

    pub fn list_fields(&mut self) {
        let all = rows::fields(&self.known.state, &self.find_field);
        let list = all.into_iter().map(|f| Row {
            indent: f.depth.min(24) as f32 * 14.0,
            picked: f.path == self.field,
            name: f.name,
            text: ruvi::clip(&f.value.replace('\n', "⏎"), 60),
            note: f.kind.into(),
            path: f.path,
            color: match f.kind {
                "text" => OK,
                "number" => BUSY,
                "bool" => WARN,
                _ => QUIET,
            },
            ..Row::default()
        });
        self.fields = list.collect();
    }

    /// A bool changes at once; anything else can be typed.
    pub fn pick_field(&mut self, i: usize) {
        let row = self.fields[i].clone();
        self.value_note.clear();
        if row.note == "group" || row.note == "none" {
            return;
        }
        if row.note == "bool" {
            self.set(&row.path, (row.text != "true").into());
        }
        let mut state = self.known.state.clone();
        self.value = match state.at_mut(&row.path) {
            Some(Value::Text(t)) => t.clone(),
            Some(v) => v.to_string(),
            None => String::new(),
        };
        (self.field, self.field_kind) = (row.path, row.note);
        self.list_fields();
    }

    pub fn save_field(&mut self) {
        match rows::typed(&self.field_kind, &self.value) {
            Ok(v) => {
                self.value_note.clear();
                self.set(&self.field, v);
            }
            Err(e) => self.value_note = e,
        }
    }

    fn set(&self, path: &str, value: Value) {
        self.tell([("do", "set".into()), ("path", path.into()), ("value", value)]);
    }

    // Events

    fn event(&mut self, m: &Value) {
        let ms = m.num("ms");
        let mut changes: Vec<&str> = m
            .get("changes")
            .map_or(&[][..], Value::items)
            .iter()
            .filter_map(Value::as_str)
            .collect();
        let more = format!("and {} more", m.num("more"));
        if m.num("more") > 0.0 {
            changes.push(&more);
        }
        let slow = ms > SLOW;
        let mut rows = vec![Row {
            name: m.text("what").into(),
            note: format!("{ms:.1} ms"),
            text: if slow { "slow: it held up the window".into() } else { String::new() },
            color: if slow { WARN } else { BUSY },
            ..Row::default()
        }];
        rows.extend(changes.into_iter().map(|c| Row {
            indent: 18.0,
            text: ruvi::clip(c, 110),
            ..Row::default()
        }));
        let what = m.text("what");
        self.count_work(what, ms);
        let k = &mut self.known;
        // A timer that goes on and on is one entry.
        let again = what == "timer" && k.last == what;
        k.last_times = if again { k.last_times + 1 } else { 1 };
        if again {
            rows[0].note = format!("{} times, {ms:.1} ms", k.last_times);
        } else {
            k.event += 1;
        }
        rows.iter_mut().for_each(|r| r.id = k.event);
        let old = if again { k.last_rows.min(self.events.len()) } else { 0 };
        k.last = what.into();
        k.last_rows = rows.len();
        self.events.splice(..old, rows);
        self.events.truncate(KEPT);
        self.record(m);
    }

    pub fn clear_events(&mut self) {
        self.events.clear();
        self.test_note.clear();
        self.known.last.clear();
        self.known.steps.clear();
        self.known.moments.clear();
    }

    /// The state that just came is the one after the newest event.
    fn keep_moment(&mut self) {
        let k = &mut self.known;
        k.moments.retain(|m| m.0 != k.event);
        k.moments.push((k.event, k.state.clone(), k.steps.len()));
        let extra = k.moments.len().saturating_sub(MOMENTS);
        k.moments.drain(..extra);
    }

    /// Puts the app back to how it was after the event in row `i`, and stops
    /// its timers there.
    pub fn go_back(&mut self, i: usize) {
        let id = self.events[i].id;
        // One that changed nothing left things as the one before did.
        let moment = self.known.moments.iter().rfind(|m| m.0 <= id).cloned();
        let Some((_, state, steps)) = moment else {
            self.moment = "That is too long ago to go back to".into();
            return;
        };
        self.known.steps.truncate(steps);
        let head = self.events.iter().find(|r| r.id == id);
        let head = head.map_or("", |r| &r.name);
        self.moment = format!("Back to: {}", ruvi::clip(head, 60));
        self.set_time(true);
        self.tell([
            ("do", "load".into()),
            ("what", "went back".into()),
            ("state", state),
        ]);
    }

    /// Stops the app's timers, or lets them go on.
    pub fn stop_time(&mut self) {
        self.moment.clear();
        self.set_time(!self.stopped);
    }

    fn set_time(&mut self, stopped: bool) {
        self.stopped = stopped;
        self.tell([("do", "freeze".into()), ("on", stopped.into())]);
    }

    /// Adds what was done to the test, with what it changed as notes.
    fn record(&mut self, m: &Value) {
        let step = m.text("test");
        if step.is_empty() {
            return;
        }
        let steps = &mut self.known.steps;
        // Typing is a line, not one for each letter.
        let typed = |s: &str| Some(s.strip_prefix("s.type_text(\"")?.strip_suffix("\");")?.to_string());
        if let (Some(more), Some(before)) = (typed(step), steps.last().and_then(|s| typed(s))) {
            let all = format!("s.type_text(\"{before}{more}\");");
            *steps.last_mut().expect("just seen") = all;
            return;
        }
        steps.push(step.into());
        if typed(step).is_none() {
            let changes = m.get("changes").map_or(&[][..], Value::items);
            let notes = changes.iter().filter_map(Value::as_str).take(3);
            steps.extend(notes.map(|c| format!("// {c}")));
        }
    }

    /// Writes what was done as a test, to a new file in the app's `tests/`.
    pub fn save_test(&mut self) {
        self.test_note = match self.write_test() {
            Ok(file) => format!("Saved {file}"),
            Err(e) => e,
        };
    }

    fn write_test(&self) -> Result<String, String> {
        if self.known.steps.is_empty() {
            return Err("Use the app first: what you do becomes the test".into());
        }
        let manifest = std::fs::read_to_string(self.known.root.join("Cargo.toml"));
        let manifest = manifest.map_err(|e| format!("Cargo.toml: {e}"))?;
        let name = manifest
            .lines()
            .find_map(|l| l.trim().strip_prefix("name")?.trim().strip_prefix('=')?.trim().strip_prefix('"')?.split('"').next())
            .ok_or("Cargo.toml has no name")?;
        let test = rows::test(&name.replace('-', "_"), &self.known.steps);
        let dir = self.known.root.join("tests");
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        for n in 1.. {
            let file = if n == 1 { "recorded.rs".into() } else { format!("recorded_{n}.rs") };
            let new = std::fs::OpenOptions::new().write(true).create_new(true).open(dir.join(&file));
            match new {
                Ok(mut f) => {
                    std::io::Write::write_all(&mut f, test.as_bytes()).map_err(|e| e.to_string())?;
                    return Ok(format!("tests/{file}"));
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(e.to_string()),
            }
        }
        unreachable!("there is always another number")
    }

    // Performance

    fn count_work(&mut self, what: &str, ms: f64) {
        if ms == 0.0 {
            return;
        }
        let all = &mut self.known.work;
        match all.iter_mut().find(|w| w.what == what) {
            Some(w) => {
                w.times += 1;
                w.total += ms;
                w.worst = w.worst.max(ms);
            }
            None => all.push(Work { what: what.into(), times: 1, total: ms, worst: ms }),
        }
        all.sort_by(|a, b| b.worst.total_cmp(&a.worst));
        all.truncate(Self::WORK_MAX);
        let rows = all.iter().map(|w| Row {
            name: ruvi::clip(&w.what, 60),
            text: format!("{:.1} ms at worst, {:.1} ms on average", w.worst, w.total / w.times as f64),
            note: if w.times == 1 { "once".into() } else { format!("{} times", w.times) },
            color: if w.worst > SLOW { WARN } else { BUSY },
            ..Row::default()
        });
        self.work = rows.collect();
    }

    fn graph(&mut self, times: &[Value]) {
        let frames = &mut self.known.frames;
        frames.extend(times.iter().filter_map(|t| match t.items() {
            [l, d] => Some((l.as_f64()? as f32, d.as_f64()? as f32)),
            _ => None,
        }));
        let extra = frames.len().saturating_sub(FRAMES);
        frames.drain(..extra);
        if frames.is_empty() {
            return;
        }
        let high = |ms: f32| (ms / GRAPH_MS * GRAPH).min(GRAPH);
        let bars = frames.iter().enumerate().map(|(i, &(l, d))| {
            let (layout, both) = (high(l), high(l + d));
            Bar {
                x: i as f32 * 100.0 / FRAMES as f32,
                layout_top: GRAPH - layout,
                layout,
                draw_top: GRAPH - both,
                draw: both - layout,
                late: l + d > SLOW as f32,
            }
        });
        self.bars = bars.collect();
        let mut all: Vec<f32> = frames.iter().map(|(l, d)| l + d).collect();
        all.sort_by(f32::total_cmp);
        self.typical = format!("{:.1} ms", all[all.len() / 2]);
        self.slowest = format!("{:.1} ms", all[all.len() - 1]);
        self.late = self.bars.iter().filter(|b| b.late).count();
    }

    pub fn clear_work(&mut self) {
        self.known.work.clear();
        self.known.frames.clear();
        self.work.clear();
        self.bars.clear();
        (self.typical, self.slowest, self.late) = Default::default();
    }

    // Problems

    fn list_issues(&mut self, all: &Value) {
        let list = all.items().iter().map(|i| {
            let times = i.num("times");
            let times = if times > 1.0 { format!(", {times} times") } else { String::new() };
            Row {
                id: i.num("n") as usize,
                name: i.text("kind").into(),
                text: i.text("message").into(),
                note: format!("{}{times}", i.text("place")),
                color: match i.text("level") {
                    "error" => BAD,
                    "warning" => WARN,
                    _ => QUIET,
                },
                path: i.text("level").into(),
                ..Row::default()
            }
        });
        self.issues = list.collect();
        // The worst come first, so these are the ones to start with.
        self.issues.truncate(Self::ISSUES_MAX);
        self.hints = self.issues.iter().filter(|i| i.path == "hint").count();
        self.problems = self.issues.len() - self.hints;
    }

    /// Shows the element a problem is about.
    pub fn pick_issue(&mut self, i: usize) {
        let n = self.issues[i].id;
        if n > 0 {
            self.tab = "elements".into();
            self.pick(n);
            self.tell([("do", "outline".into()), ("n", n.into())]);
            self.ask_elements();
        }
    }

    // Network

    fn list_requests(&mut self) {
        let list = self.known.requests.iter().enumerate().rev().map(|(i, r)| {
            let (note, color) = match &r.answer {
                None => ("waiting".to_string(), BUSY),
                Some(a) if !a.text("error").is_empty() => ("failed".into(), BAD),
                Some(a) => {
                    let status = a.num("status");
                    let how = if a.text("how").is_empty() { "" } else { ", faked" };
                    let ms = a.num("ms");
                    let color = if status >= 400.0 { WARN } else { OK };
                    (format!("{status}, {ms:.0} ms{how}"), color)
                }
            };
            Row {
                id: i + 1,
                name: r.method.clone(),
                text: ruvi::clip(&r.url, 70),
                note,
                color,
                picked: i + 1 == self.request,
                ..Row::default()
            }
        });
        self.requests = list.collect();
        self.show_request();
    }

    pub fn pick_request(&mut self, i: usize) {
        self.request = self.requests[i].id;
        let r = &self.known.requests[self.request - 1];
        let answer = r.answer.as_ref();
        let status = answer.map_or(200.0, |a| a.num("status"));
        self.answer_status = if status > 0.0 { status.to_string() } else { "200".into() };
        self.answer_body = answer.map_or(String::new(), |a| a.text("body").into());
        self.list_requests();
    }

    fn show_request(&mut self) {
        self.request_text.clear();
        let Some(r) = self.request.checked_sub(1).and_then(|i| self.known.requests.get(i)) else {
            self.request = 0;
            return;
        };
        self.request_title = ruvi::clip(&format!("{} {}", r.method, r.url), 90);
        let mut text = Vec::new();
        let mut part = |title: &str, m: &Value| {
            text.push((title.to_string(), true));
            let headers = m.get("headers").map_or(&[][..], Value::items);
            text.extend(headers.iter().filter_map(|h| Some((h.as_str()?.to_string(), false))));
            text.push((m.text("body").to_string(), false));
        };
        part("Sent", &r.sent);
        match &r.answer {
            None => {}
            Some(a) if !a.text("error").is_empty() => part(a.text("error"), a),
            Some(a) => part(&format!("Answered {}", a.num("status")), a),
        }
        for (text, title) in text {
            self.request_text.extend(rows::lines(&text, 80).into_iter().map(|text| Row {
                text,
                color: if title { BUSY } else { QUIET },
                ..Row::default()
            }));
        }
    }

    /// Answers this request's address with what is typed, from now on.
    pub fn answer_with(&mut self) {
        let status = self.answer_status.trim().parse().unwrap_or(200u32);
        let body = self.answer_body.clone();
        self.add_rule(&[
            ("then", "answer".into()),
            ("status", status.into()),
            ("body", body.into()),
        ]);
    }

    pub fn make_fail(&mut self) {
        self.add_rule(&[("then", "fail".into())]);
    }

    pub fn slow_down(&mut self) {
        self.add_rule(&[("then", "wait".into()), ("delay", 2000.into())]);
    }

    fn add_rule(&mut self, then: &[(&str, Value)]) {
        let Some(r) = self.request.checked_sub(1).and_then(|i| self.known.requests.get(i)) else {
            return;
        };
        // One rule for an address; a query doesn't make it another one.
        let base = r.url.split('?').next().unwrap_or_default();
        let url = if base == r.url { base.to_string() } else { format!("{base}?*") };
        let method = r.method.clone();
        self.known
            .rules
            .retain(|r| (r.text("url"), r.text("method")) != (&url, &method));
        let mut rule = vec![("url".to_string(), url.into()), ("method".into(), method.into())];
        rule.extend(then.iter().map(|(k, v)| (k.to_string(), v.clone())));
        self.known.rules.push(Value::Map(rule));
        self.send_rules();
    }

    pub fn drop_rule(&mut self, i: usize) {
        if i < self.known.rules.len() {
            self.known.rules.remove(i);
        }
        self.send_rules();
    }

    fn send_rules(&mut self) {
        let list = self.known.rules.iter().map(|r| Row {
            name: match r.text("then") {
                "fail" => "Fails".into(),
                "wait" => "Takes 2 s more".into(),
                _ => format!("Answers {}", r.num("status")),
            },
            text: ruvi::clip(&format!("{} {}", r.text("method"), r.text("url")), 60),
            ..Row::default()
        });
        self.rules = list.collect();
        let rules = Value::List(self.known.rules.clone());
        self.tell([("do", "rules".into()), ("rules", rules)]);
    }

    pub fn clear_requests(&mut self) {
        self.known.requests.clear();
        self.list_requests();
    }

    pub fn clear_output(&mut self) {
        self.output.clear();
    }
}
