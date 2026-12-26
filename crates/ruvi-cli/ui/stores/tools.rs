//! What the tools window shows, all of it from the messages of the runner,
//! and the actions that send orders back.

use crate::edit;
use crate::faults::Fault;
use crate::rows::{self, Element};
use crate::runner::{Message, Order};
use ruvi::color::hex;
use ruvi::dev::Value;
use ruvi::Color;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;

const OK: Color = hex("#34d399");
const BUSY: Color = hex("#38bdf8");
const BAD: Color = hex("#f87171");
const WARN: Color = hex("#fbbf24");
const QUIET: Color = hex("#9ca7c1");
const PLAIN: Color = hex("#e8ecf6");
/// Components, and what runs when something happens.
const PART: Color = hex("#c4b5fd");

/// The tabs, in order: Ctrl+1 is the first.
const TABS: [&str; 7] = [
    "elements",
    "state",
    "events",
    "problems",
    "performance",
    "network",
    "output",
];

/// The most events, requests and lines kept.
const KEPT: usize = 500;
/// Characters in one line of output.
const WIDTH: usize = 160;
/// An action slower than this drops a frame.
const SLOW: f64 = 16.0;
/// The most moments that can be gone back to.
const MOMENTS: usize = 60;
/// Frames in the graph, its height, and the milliseconds that is.
const FRAMES: usize = 240;
const GRAPH: f32 = 160.0;
const GRAPH_MS: f32 = 33.3;
/// The height of a row of the long lists, and how far one in another is moved.
const ROW: f32 = 24.0;
const STEP: f32 = 14.0;
/// Slow motion: a fifth of the speed.
const SLOWLY: f64 = 0.2;
/// The most lines about what is wrong with a build.
const FAULT_LINES: usize = 100;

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
    /// Why there is no new version of the app, or no app; empty if there is.
    pub broken: String,
    pub help: bool,
    /// A short answer in a corner: something was copied.
    pub told: bool,
    pub tell_text: String,

    /// The menu with what changes how the app is shown.
    pub view: bool,
    pub outlines: bool,
    pub redraws: bool,
    pub slowly: bool,
    /// `dark` or `light`; empty for what the app itself says.
    pub mode: String,
    /// The size of the app's window.
    pub window: String,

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
    pub written: String,
    pub classes: String,
    pub can_edit: bool,
    pub edit_note: String,
    pub edit_bad: bool,
    /// The elements it is in, outermost first.
    #[ruvi(max = 24)]
    pub crumbs: Vec<Row>,
    /// What it is given, and the events it hears.
    #[ruvi(max = 40)]
    pub attributes: Vec<Row>,
    /// Its colors, border and text.
    #[ruvi(max = 12)]
    pub looks: Vec<Row>,
    #[ruvi(max = 12)]
    pub layout: Vec<Row>,
    pub margin: Edges,
    pub padding: Edges,

    pub fields: Vec<Row>,
    pub find_field: String,
    pub field: String,
    pub field_kind: String,
    /// The field is a list, or is in one.
    pub is_list: bool,
    pub in_list: bool,
    /// It is typed as JSON, which can be all of a list.
    pub as_json: bool,
    pub value: String,
    pub json: String,
    pub value_note: String,

    pub events: Vec<Row>,
    pub find_event: String,
    pub hide_timers: bool,
    /// The event picked, 0 for none.
    pub event: usize,
    pub event_title: String,
    pub event_note: String,
    pub event_slow: bool,
    /// The element it was on.
    pub event_element: usize,
    pub event_changes: Vec<Row>,
    /// The app's timers are stopped, to look at a moment.
    pub stopped: bool,
    /// The moment the app was put back to.
    pub moment: String,
    pub test_note: String,

    /// The last frames, oldest first.
    #[ruvi(max = 240)]
    pub bars: Vec<Bar>,
    pub typical: String,
    pub slowest: String,
    pub most: String,
    pub late: usize,
    /// The frame that was clicked in the graph.
    pub frame: String,
    /// What frames were drawn for, most often first.
    #[ruvi(max = 20)]
    pub causes: Vec<Row>,
    /// Boxes, labels and memory.
    #[ruvi(max = 8)]
    pub counts: Vec<Row>,
    /// What took longest, by what it was.
    #[ruvi(max = 50)]
    pub work: Vec<Row>,

    #[ruvi(max = 50)]
    pub issues: Vec<Row>,
    /// Those found that there is no room for.
    pub more_issues: usize,
    pub find_issue: String,
    /// `all`, `problems` or `hints`.
    #[ruvi(default = "all")]
    pub level: String,
    pub problems: usize,
    pub hints: usize,
    /// What is wrong with the build, line by line.
    #[ruvi(max = 100)]
    pub faults: Vec<Row>,

    pub requests: Vec<Row>,
    pub find_request: String,
    /// The request picked: its number, 0 for none.
    pub request: usize,
    pub request_title: String,
    pub request_text: Vec<Row>,
    pub answer_status: String,
    pub answer_body: String,
    #[ruvi(max = 30)]
    pub rules: Vec<Row>,

    pub output: Vec<Row>,
    pub find_output: String,
    /// `all`, `warnings` or `errors`.
    #[ruvi(default = "all")]
    pub output_level: String,
    /// Scroll to what is new.
    #[ruvi(default = true)]
    pub follow: bool,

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
    /// What is under it is listed.
    pub open: bool,
    /// There is nothing under it.
    #[ruvi(default = true)]
    pub leaf: bool,
    /// What sort of line it is, where a list has several.
    pub kind: String,
}

/// The space on each side of an element.
#[derive(ruvi::Store)]
pub struct Edges {
    #[ruvi(default = "0")]
    pub top: String,
    #[ruvi(default = "0")]
    pub right: String,
    #[ruvi(default = "0")]
    pub bottom: String,
    #[ruvi(default = "0")]
    pub left: String,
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
    pub picked: bool,
}

/// What the lists are made from.
#[derive(Default)]
struct Known {
    root: PathBuf,
    elements: Vec<Element>,
    /// Those whose children aren't listed.
    closed: HashSet<usize>,
    /// The `.rui` files, as they were when the app was built.
    sources: HashMap<String, String>,
    state: Value,
    /// Fields that are open or closed other than at first.
    turned: HashSet<String>,
    requests: Vec<Request>,
    rules: Vec<Value>,
    /// Newest first.
    events: Vec<Happened>,
    /// The number of the newest event.
    event: usize,
    /// The state after an event, by its number, and the steps up to there.
    moments: Vec<(usize, Value, usize)>,
    /// The lines of a test that does what was done.
    steps: Vec<String>,
    frames: Vec<Frame>,
    work: Vec<Work>,
    issues: Vec<Value>,
    faults: Vec<Fault>,
    output: Vec<Row>,
    /// What is outlined in the app because the pointer is on it here.
    peeked: usize,
}

/// Something that happened in the app.
#[derive(Default)]
struct Happened {
    id: usize,
    what: String,
    ms: f64,
    times: usize,
    changes: Vec<String>,
    element: usize,
}

/// Everything of one kind that happened.
struct Work {
    what: String,
    times: usize,
    total: f64,
    worst: f64,
}

struct Frame {
    layout: f32,
    draw: f32,
    cause: String,
}

#[derive(Default)]
struct Request {
    id: usize,
    method: String,
    url: String,
    sent: Value,
    answer: Option<Value>,
}

/// `#rrggbb`, or with how much shows, as the app writes colors.
fn color(text: &str) -> Option<Color> {
    let digits = text.strip_prefix('#')?;
    let right = matches!(digits.len(), 6 | 8) && digits.chars().all(|c| c.is_ascii_hexdigit());
    right.then(|| hex(text))
}

/// Whether `tag` is one of ruvi's own elements, not a component.
fn plain_tag(tag: &str) -> bool {
    let own = "row col box text icon img line scroll overlay slot template";
    own.split(' ').any(|t| t == tag)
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
                let runs = s.starts_with("Running");
                self.light = if runs { OK } else { BUSY };
                if runs {
                    self.broken.clear();
                }
                self.log("ruvi dev", &s, QUIET);
                self.status = s;
            }
            Message::Problem(s) => {
                self.light = BAD;
                self.log("ruvi dev", &s, BAD);
                self.broken = match self.known.faults.iter().find(|f| f.error) {
                    Some(f) if f.file.is_empty() => f.message.clone(),
                    Some(f) => format!("{}: {}", f.place(), f.message),
                    None => s.clone(),
                };
                self.status = s;
            }
            Message::Faults(all) => {
                self.known.faults = all;
                self.list_faults();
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

    /// Where one of the app's files is.
    pub fn app_file(&self, file: &str) -> PathBuf {
        self.known.root.join(file)
    }

    fn log(&mut self, name: &str, text: &str, color: Color) {
        for text in rows::lines(text, WIDTH) {
            let row = Row {
                name: name.into(),
                text,
                color,
                ..Row::default()
            };
            if self.lists_line(&row) {
                self.output.push(row.clone());
            }
            self.known.output.push(row);
        }
        let most = KEPT * 4;
        let old = self.known.output.len().saturating_sub(most);
        self.known.output.drain(..old);
        let old = self.output.len().saturating_sub(most);
        self.output.drain(..old);
        self.show_last();
    }

    fn lists_line(&self, r: &Row) -> bool {
        let level = match self.output_level.as_str() {
            "errors" => r.color == BAD,
            "warnings" => r.color == BAD || r.color == WARN,
            _ => true,
        };
        level && ruvi::Query::new(&self.find_output).matches(&r.text)
    }

    fn show_last(&self) {
        if self.follow && self.tab == "output" {
            ruvi::reveal("output", f32::MAX, f32::MAX);
        }
    }

    pub fn list_output(&mut self) {
        let all = self.known.output.iter().filter(|r| self.lists_line(r));
        self.output = all.cloned().collect();
        self.show_last();
    }

    pub fn copy_output(&mut self) {
        let all: Vec<&str> = self.output.iter().map(|r| r.text.as_str()).collect();
        self.copied(all.join("\n"), "The output");
    }

    /// Puts `text` on the clipboard and says so.
    fn copied(&mut self, text: String, what: &str) {
        ruvi::copy(text);
        (self.told, self.tell_text) = (true, format!("{what} is on the clipboard"));
    }

    fn app_says(&mut self, m: &Value) {
        match m.text("is") {
            "hello" => {
                self.known.root = m.text("root").into();
                let name = Path::new(m.text("root")).file_name();
                self.app = name.map_or("app".into(), |n| n.to_string_lossy().into());
                (self.picking, self.stopped) = (false, false);
                self.moment.clear();
                self.known.sources.clear();
                self.known.closed.clear();
                self.known.peeked = 0;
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
                self.count(m);
                if self.tab == "elements" {
                    self.ask_elements();
                }
            }
            "elements" => {
                self.known.elements = m.get("all").map(rows::elements).unwrap_or_default();
                if self.known.sources.is_empty() {
                    self.read_sources();
                }
                if let Some(n) = m.get("picked") {
                    self.picking = false;
                    self.tab = "elements".into();
                    self.pick(n.as_f64().unwrap_or(0.0) as usize);
                    self.show_picked();
                } else if self.picked > 0 && self.edit_note.is_empty() {
                    self.show_element();
                }
                self.list_elements();
            }
            "picking" => self.picking = m.get("on") == Some(&Value::Bool(true)),
            "issues" => {
                self.known.issues = m.get("issues").map_or(Vec::new(), |i| i.items().to_vec());
                self.list_issues();
            }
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
        self.point_at("", None);
        match tab {
            "elements" => self.ask_elements(),
            "output" => self.show_last(),
            _ => {}
        }
    }

    /// Ctrl+1 to Ctrl+7.
    pub fn open_nth(&mut self, n: usize) {
        if let Some(tab) = n.checked_sub(1).and_then(|n| TABS.get(n)) {
            self.open(tab);
        }
    }

    /// Ctrl+F: the search box of this tab. False if it has none.
    pub fn search(&mut self) -> bool {
        let field = match self.tab.as_str() {
            "elements" => "find",
            "state" => "find_field",
            "events" => "find_event",
            "problems" => "find_issue",
            "network" => "find_request",
            "output" => "find_output",
            _ => return false,
        };
        ruvi::focus_all(format!("tools.{field}"));
        true
    }

    /// Ctrl+L: empties the list of this tab.
    pub fn clear(&mut self) {
        match self.tab.as_str() {
            "events" => self.clear_events(),
            "performance" => self.clear_work(),
            "network" => self.clear_requests(),
            "output" => self.clear_output(),
            _ => {}
        }
    }

    /// The up and down keys: the row before or after the picked one.
    pub fn step(&mut self, by: i32) {
        let list = match self.tab.as_str() {
            "elements" => &self.elements,
            "state" => &self.fields,
            "events" => &self.events,
            "network" => &self.requests,
            _ => return,
        };
        let Some(last) = list.len().checked_sub(1) else {
            return;
        };
        let now = list.iter().position(|r| r.picked);
        let i = match now {
            Some(i) => i.saturating_add_signed(by as isize).min(last),
            None if by < 0 => last,
            None => 0,
        };
        match self.tab.as_str() {
            "elements" => self.pick_row(i),
            "state" => self.show_field(i),
            "events" => self.pick_event(i),
            _ => self.pick_request(i),
        }
        let list = self.tab.clone();
        ruvi::reveal(list, i as f32 * ROW, (i + 1) as f32 * ROW);
    }

    /// The left and right keys: closes or opens the picked row; closed, left
    /// goes to the one it is in.
    pub fn unfold(&mut self, open: bool) {
        let list = match self.tab.as_str() {
            "elements" => &self.elements,
            "state" => &self.fields,
            _ => return,
        };
        let Some(i) = list.iter().position(|r| r.picked) else {
            return;
        };
        if !list[i].leaf && list[i].open != open {
            return match self.tab.as_str() {
                "elements" => self.fold(i),
                _ => self.fold_field(i),
            };
        }
        if open {
            return self.step(1);
        }
        let up = list[..i].iter().rposition(|r| r.indent < list[i].indent);
        if let Some(up) = up {
            self.step(up as i32 - i as i32);
        }
    }

    /// Esc: stops picking, or closes the list of keys.
    pub fn stop(&mut self) -> bool {
        if self.picking {
            self.start_picking();
            return true;
        }
        std::mem::take(&mut self.help)
    }

    // How the app is shown

    fn switch(&self, what: &str, on: bool) {
        self.tell([("do", what.into()), ("on", on.into())]);
    }

    /// Outlines every element in the app.
    pub fn turn_outlines(&mut self) {
        self.outlines = !self.outlines;
        self.switch("outlines", self.outlines);
    }

    /// Marks what each redraw changed.
    pub fn turn_redraws(&mut self) {
        self.redraws = !self.redraws;
        self.switch("changes", self.redraws);
    }

    pub fn turn_slowly(&mut self) {
        self.slowly = !self.slowly;
        let speed = if self.slowly { SLOWLY } else { 1.0 };
        self.tell([("do", "speed".into()), ("to", speed.into())]);
    }

    /// Shows the app in this mode, or in its own again.
    pub fn show_mode(&mut self, mode: &str) {
        self.mode = if self.mode == mode { "" } else { mode }.into();
        self.tell([("do", "mode".into()), ("to", self.mode.clone().into())]);
    }

    /// Makes the app's window this wide, as a phone or a tablet is.
    pub fn set_width(&mut self, width: f32) {
        self.tell([("do", "size".into()), ("w", width.into())]);
    }

    /// The pointer is on a row here: outlines its element in the app.
    pub fn point_at(&mut self, id: &str, item: Option<usize>) {
        let list = match id {
            "element" => &self.elements,
            "crumb" => &self.crumbs,
            "issue" => &self.issues,
            _ => &Vec::new(),
        };
        let n = item.and_then(|i| list.get(i)).map_or(0, |r| r.id);
        if std::mem::replace(&mut self.known.peeked, n) != n {
            self.tell([("do", "peek".into()), ("n", n.into())]);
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
        let k = &self.known;
        let all = rows::tree(&k.elements, &self.find, self.inside, &k.closed);
        let list = all.into_iter().map(|node| {
            let e = node.element;
            Row {
                id: e.n,
                indent: node.depth.min(24) as f32 * STEP,
                name: format!("<{}>", e.tag),
                text: match e.text.is_empty() {
                    true => summary(source(&k.sources, &e.file), e),
                    false => format!("{:?}", ruvi::clip(&e.text, 80)),
                },
                note: if e.times > 1 { format!("× {}", e.times) } else { String::new() },
                color: match (e.shown(), plain_tag(&e.tag)) {
                    (false, _) => QUIET,
                    (_, true) => BUSY,
                    (_, false) => PART,
                },
                picked: e.n == self.picked,
                open: node.open,
                leaf: node.leaf,
                ..Row::default()
            }
        });
        self.elements = list.collect();
    }

    pub fn toggle_inside(&mut self) {
        self.list_elements();
    }

    /// Lists what is in the element of row `i`, or not any more.
    pub fn fold(&mut self, i: usize) {
        let n = self.elements[i].id;
        if !self.known.closed.remove(&n) {
            self.known.closed.insert(n);
        }
        self.list_elements();
    }

    pub fn open_all(&mut self) {
        self.known.closed.clear();
        self.list_elements();
    }

    pub fn close_all(&mut self) {
        let ups = self.known.elements.iter().map(|e| e.up).collect();
        self.known.closed = ups;
        self.list_elements();
    }

    /// Shows the element in row `i`, and outlines it in the app.
    pub fn pick_row(&mut self, i: usize) {
        self.pick_element(self.elements[i].id);
    }

    pub fn pick_crumb(&mut self, i: usize) {
        self.pick_element(self.crumbs[i].id);
        self.show_picked();
    }

    fn pick_element(&mut self, n: usize) {
        self.pick(n);
        self.tell([("do", "outline".into()), ("n", self.picked.into())]);
        self.list_elements();
    }

    /// Scrolls the list to the picked element, and opens what it is in.
    fn show_picked(&mut self) {
        let mut n = self.picked;
        while let Some(e) = self.known.elements.iter().find(|e| e.n == n) {
            n = e.up;
            self.known.closed.remove(&n);
        }
        self.list_elements();
        if let Some(i) = self.elements.iter().position(|r| r.picked) {
            // With a few rows around it.
            let top = (i as f32 - 3.0).max(0.0) * ROW;
            ruvi::reveal("elements", top, (i + 4) as f32 * ROW);
        }
    }

    /// Shows element `n`; one inside a built-in component stands for that,
    /// unless those are listed.
    fn pick(&mut self, mut n: usize) {
        let find = |n: usize| self.known.elements.iter().find(|e| e.n == n);
        while let Some(e) = find(n).filter(|e| e.built_in() && !self.inside) {
            n = e.up;
        }
        self.picked = find(n).map_or(0, |e| e.n);
        self.edit_note.clear();
        self.edit_bad = false;
        self.classes.clear();
        if let Some(e) = find(self.picked) {
            let source = source(&self.known.sources, &e.file);
            self.classes = edit::classes(source, e.line, e.col).unwrap_or_default();
        }
        self.show_element();
    }

    /// What there is to say about the picked element, as it is now.
    fn show_element(&mut self) {
        let find = |n: usize| self.known.elements.iter().find(|e| e.n == n);
        let Some(e) = find(self.picked) else {
            (self.picked, self.tag) = (0, String::new());
            return;
        };
        self.tag = format!("<{}>", e.tag);
        self.place = format!("{}:{}:{}", e.file, e.line, e.col);
        let [x, y, w, h] = e.rect;
        self.size = match e.shown() {
            true => format!("{w:.0} x {h:.0} at {x:.0}, {y:.0}"),
            false => "Not on screen now".into(),
        };
        self.can_edit = !e.built_in();
        let source = source(&self.known.sources, &e.file);
        let line = source.lines().nth(e.line.saturating_sub(1)).unwrap_or("");
        self.written = ruvi::clip(line.trim(), 160);

        let mut crumbs = Vec::new();
        let mut up = e.up;
        while let Some(e) = find(up) {
            if self.inside || !e.built_in() {
                crumbs.push(Row {
                    id: e.n,
                    name: e.tag.clone(),
                    ..Row::default()
                });
            }
            up = e.up;
        }
        crumbs.truncate(Self::CRUMBS_MAX);
        crumbs.reverse();
        self.crumbs = crumbs;

        let attributes = edit::attributes(source, e.line, e.col).into_iter();
        let attributes = attributes.filter(|(name, _)| name != "class");
        self.attributes = attributes
            .map(|(name, value)| self.attribute(name, value))
            .take(Self::ATTRIBUTES_MAX)
            .collect();

        let looks = e.looks.split("  ·  ").filter(|l| !l.is_empty());
        self.looks = looks
            .map(|l| {
                let (name, value) = l.split_once(' ').unwrap_or((l, ""));
                let shown = value.split(' ').find_map(color);
                Row {
                    name: match name {
                        "bg" => "background",
                        name => name,
                    }
                    .into(),
                    text: value.into(),
                    leaf: shown.is_none(),
                    color: shown.unwrap_or(QUIET),
                    ..Row::default()
                }
            })
            .collect();

        let none = Value::Null;
        let l = e.layout.as_ref().unwrap_or(&none);
        self.margin = edges(l.get("margin"));
        self.padding = edges(l.get("padding"));
        let gap = l.get("gap").map_or(&[][..], Value::items);
        let gap = match gap {
            [a, b] if a == b => a.to_string(),
            [a, b] => format!("{a} across, {b} down"),
            _ => String::new(),
        };
        let about = |name| (name, l.text(name).to_string());
        let layout = [
            ("lays out as", l.text("flow").to_string()),
            about("width"),
            about("height"),
            about("limits"),
            ("gap", if gap == "0" { String::new() } else { gap }),
            about("justify"),
            about("align"),
        ];
        // At the start is where things are anyway.
        let said = |(_, v): &(&str, String)| !v.is_empty() && v != "start";
        let layout = layout.into_iter().filter(said);
        self.layout = layout
            .map(|(name, text)| Row {
                name: name.into(),
                text,
                ..Row::default()
            })
            .collect();
    }

    /// An attribute as a row: with what a bound one is now, if that is a
    /// field.
    fn attribute(&self, name: String, value: String) -> Row {
        let bound = name.starts_with(':') || name.starts_with("v-");
        let now = bound.then(|| rows::at(&self.known.state, &value)).flatten();
        let note = match now {
            Some(Value::List(l)) => format!("{} items", l.len()),
            Some(Value::Map(_)) | None => String::new(),
            Some(v) => ruvi::clip(&v.to_string(), 40),
        };
        Row {
            color: match name.starts_with('@') {
                true => WARN,
                false if bound => OK,
                false => PLAIN,
            },
            text: if value.is_empty() { "yes".into() } else { value },
            name,
            note,
            ..Row::default()
        }
    }

    pub fn copy_place(&mut self) {
        self.copied(self.place.clone(), "Where it is");
    }

    /// Writes the classes to the file, if they are right. Hot reload does
    /// the rest.
    pub fn save_classes(&mut self) {
        self.edit_bad = false;
        match self.write_classes() {
            Ok(()) => {
                self.edit_note = "Saved".into();
                // The numbers of lines are the same, so the rest still fits.
                self.read_sources();
            }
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

    /// Reads the files that the elements are in.
    fn read_sources(&mut self) {
        let k = &mut self.known;
        k.sources.clear();
        for e in k.elements.iter().filter(|e| !e.built_in()) {
            if !k.sources.contains_key(&e.file) {
                let text = std::fs::read_to_string(k.root.join(&e.file));
                k.sources.insert(e.file.clone(), text.unwrap_or_default());
            }
        }
    }

    /// Opens the picked element's file in the editor.
    pub fn open_editor(&mut self) {
        if self.tab == "elements" && self.picked > 0 && self.can_edit {
            self.edit_at(&self.place.clone());
        }
    }

    /// Opens `place`, like `ui/app.rui:12:5`, in the editor.
    fn edit_at(&mut self, place: &str) {
        let at = self.known.root.join(place);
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
            let why = "No editor found; set RUVI_EDITOR to one that takes -g file:line";
            (self.told, self.tell_text) = (true, why.into());
        }
    }

    // State

    pub fn list_fields(&mut self) {
        let k = &self.known;
        let all = rows::fields(&k.state, &self.find_field, &k.turned);
        let list = all.into_iter().map(|f| Row {
            indent: f.depth.min(24) as f32 * STEP,
            picked: f.path == self.field && f.kind != "more",
            leaf: f.kind != "group" || f.value == "0 items",
            name: f.name,
            text: match f.kind {
                "text" => format!("{:?}", ruvi::clip(&f.value, 100)),
                _ => f.value,
            },
            note: f.kind.into(),
            path: f.path,
            open: f.open,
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

    /// Lists what is in the field of row `i`, or not any more.
    pub fn fold_field(&mut self, i: usize) {
        let path = self.fields[i].path.clone();
        if !self.known.turned.remove(&path) {
            self.known.turned.insert(path);
        }
        self.list_fields();
    }

    /// A bool changes at once; anything else can be typed.
    pub fn pick_field(&mut self, i: usize) {
        let row = self.fields[i].clone();
        if row.note == "bool" {
            self.set(&row.path, (row.text != "true").into());
        }
        if row.note == "group" {
            self.fold_field(i);
        }
        self.show_field(i);
    }

    fn show_field(&mut self, i: usize) {
        let row = self.fields[i].clone();
        if row.note == "more" {
            return;
        }
        self.value_note.clear();
        let value = rows::at(&self.known.state, &row.path);
        self.is_list = matches!(value, Some(Value::List(_)));
        self.in_list = row.path.rsplit_once('.').is_some_and(|(up, _)| {
            matches!(rows::at(&self.known.state, up), Some(Value::List(_)))
        });
        // What an empty one can hold isn't known here.
        self.as_json = row.note == "none";
        self.value = match value {
            Some(Value::Text(t)) => t.clone(),
            Some(v) if row.leaf => v.to_string(),
            _ => String::new(),
        };
        self.json = value.map_or(String::new(), rows::pretty);
        (self.field, self.field_kind) = (row.path, row.note);
        self.list_fields();
    }

    /// Types the field as JSON, or not any more.
    pub fn edit_json(&mut self) {
        self.as_json = !self.as_json;
        self.value_note.clear();
        let v = rows::at(&self.known.state, &self.field);
        self.json = v.map_or(String::new(), rows::pretty);
    }

    pub fn save_field(&mut self) {
        let typed = match self.as_json {
            true => rows::typed("json", &self.json),
            false => rows::typed(&self.field_kind, &self.value),
        };
        match typed {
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

    pub fn add_item(&mut self) {
        if let Some(list) = rows::longer(&self.known.state, &self.field) {
            self.set(&self.field, list);
        }
    }

    pub fn copy_item(&mut self) {
        if let Some((path, list)) = rows::with_item(&self.known.state, &self.field, true) {
            self.set(&path, list);
        }
    }

    pub fn remove_item(&mut self) {
        if let Some((path, list)) = rows::with_item(&self.known.state, &self.field, false) {
            self.set(&path, list);
            self.field.clear();
        }
    }

    /// Copies the picked field as JSON, or all of the state.
    pub fn copy_json(&mut self) {
        let v = rows::at(&self.known.state, &self.field);
        let json = rows::pretty(v.unwrap_or(&self.known.state));
        let what = if v.is_some() { self.field.clone() } else { "The state".into() };
        self.copied(json, &what);
    }

    // Events

    fn event(&mut self, m: &Value) {
        let (what, ms) = (m.text("what"), m.num("ms"));
        let changes = m.get("changes").map_or(&[][..], Value::items).iter();
        let mut changes: Vec<String> = changes.filter_map(Value::as_str).map(Into::into).collect();
        if m.num("more") > 0.0 {
            changes.push(format!("and {} more", m.num("more")));
        }
        self.count_work(what, ms);
        let k = &mut self.known;
        // A timer that goes on and on is one entry.
        let again = what == "timer" && k.events.first().is_some_and(|e| e.what == what);
        let times = if again { k.events.remove(0).times + 1 } else { 1 };
        if !again {
            k.event += 1;
        }
        let new = Happened {
            id: k.event,
            what: what.into(),
            ms,
            times,
            changes,
            element: m.num("n") as usize,
        };
        k.events.insert(0, new);
        k.events.truncate(KEPT);
        self.record(m);
        self.list_events();
    }

    pub fn list_events(&mut self) {
        let query = ruvi::Query::new(&self.find_event);
        let found = |e: &&Happened| {
            let hidden = self.hide_timers && e.what == "timer";
            !hidden && (query.matches(&e.what) || e.changes.iter().any(|c| query.matches(c)))
        };
        let all = self.known.events.iter().filter(found);
        let list = all.map(|e| Row {
            id: e.id,
            name: ruvi::clip(&e.what, 60),
            text: match e.changes.as_slice() {
                [] => String::new(),
                [one] => ruvi::clip(one, 110),
                [one, more @ ..] => format!("{}  +{}", ruvi::clip(one, 90), more.len()),
            },
            note: match e.times {
                1 => time(e.ms),
                n => format!("{n} times, {:.1} ms", e.ms),
            },
            color: if e.ms > SLOW { WARN } else { BUSY },
            picked: e.id == self.event,
            ..Row::default()
        });
        self.events = list.collect();
        self.show_event();
    }

    /// Shows what the event in row `i` changed.
    pub fn pick_event(&mut self, i: usize) {
        self.event = self.events[i].id;
        self.list_events();
    }

    fn show_event(&mut self) {
        let e = self.known.events.iter().find(|e| e.id == self.event);
        let Some(e) = e else {
            self.event = 0;
            return;
        };
        self.event_title = ruvi::clip(&e.what, 200);
        self.event_slow = e.ms > SLOW;
        self.event_note = match e.ms > SLOW {
            true => format!("{:.1} ms: it held up the window", e.ms),
            false => time(e.ms),
        };
        self.event_element = e.element;
        let changes = e.changes.iter().flat_map(|c| {
            // `todos.new: "a" → "b"`
            let (path, what) = c.split_once(": ").unwrap_or(("", c));
            let (old, new) = what.split_once(" → ").unwrap_or(("", what));
            let line = |kind: &str, text: &str, color| Row {
                kind: kind.into(),
                text: text.into(),
                color,
                ..Row::default()
            };
            let mut lines = Vec::new();
            if !path.is_empty() {
                lines.push(line("path", path, PLAIN));
            }
            if !old.is_empty() {
                lines.push(line("old", old, BAD));
            }
            lines.push(line("new", new, if old.is_empty() { QUIET } else { OK }));
            lines
        });
        self.event_changes = changes.collect();
    }

    /// Shows the element the event was on.
    pub fn show_event_element(&mut self) {
        let n = self.event_element;
        if n > 0 {
            self.open("elements");
            self.pick_element(n);
            self.show_picked();
        }
    }

    pub fn clear_events(&mut self) {
        self.test_note.clear();
        self.known.events.clear();
        self.known.steps.clear();
        self.known.moments.clear();
        self.list_events();
    }

    /// The state that just came is the one after the newest event.
    fn keep_moment(&mut self) {
        let k = &mut self.known;
        k.moments.retain(|m| m.0 != k.event);
        k.moments.push((k.event, k.state.clone(), k.steps.len()));
        let extra = k.moments.len().saturating_sub(MOMENTS);
        k.moments.drain(..extra);
    }

    /// Puts the app back to how it was after the picked event, and stops its
    /// timers there.
    pub fn go_back(&mut self) {
        let id = self.event;
        // One that changed nothing left things as the one before did.
        let moment = self.known.moments.iter().rfind(|m| m.0 <= id).cloned();
        let Some((_, state, steps)) = moment else {
            self.moment = "That is too long ago to go back to".into();
            return;
        };
        self.known.steps.truncate(steps);
        self.moment = format!("Back to: {}", ruvi::clip(&self.event_title, 60));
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
        add_work(all, what, ms);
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
            [l, d, rest @ ..] => Some(Frame {
                layout: l.as_f64()? as f32,
                draw: d.as_f64()? as f32,
                cause: match rest.first().and_then(Value::as_str) {
                    None | Some("") => "an animation".into(),
                    Some(cause) => cause.into(),
                },
            }),
            _ => None,
        }));
        let extra = frames.len().saturating_sub(FRAMES);
        frames.drain(..extra);
        if frames.is_empty() {
            return;
        }
        self.frame.clear();
        self.draw_bars(None);
        let mut all: Vec<f32> = self.known.frames.iter().map(Frame::both).collect();
        all.sort_by(f32::total_cmp);
        let part = |of: usize| format!("{:.1} ms", all[(all.len() * of / 100).min(all.len() - 1)]);
        (self.typical, self.most) = (part(50), part(95));
        self.slowest = part(100);
        self.late = self.bars.iter().filter(|b| b.late).count();

        let mut causes: Vec<Work> = Vec::new();
        for f in &self.known.frames {
            let ms = f64::from(f.both());
            add_work(&mut causes, &f.cause, ms);
        }
        causes.sort_by_key(|c| std::cmp::Reverse(c.times));
        let rows = causes.iter().map(|c| Row {
            name: ruvi::clip(&c.what, 60),
            text: format!("{:.1} ms on average", c.total / c.times as f64),
            note: match c.times {
                1 => "1 frame".into(),
                n => format!("{n} frames"),
            },
            color: if c.worst > SLOW { WARN } else { BUSY },
            ..Row::default()
        });
        self.causes = rows.take(Self::CAUSES_MAX).collect();
    }

    fn draw_bars(&mut self, picked: Option<usize>) {
        let high = |ms: f32| (ms / GRAPH_MS * GRAPH).min(GRAPH);
        let bars = self.known.frames.iter().enumerate().map(|(i, f)| {
            let (layout, both) = (high(f.layout), high(f.both()));
            Bar {
                x: i as f32 * 100.0 / FRAMES as f32,
                layout_top: GRAPH - layout,
                layout,
                draw_top: GRAPH - both,
                draw: both - layout,
                late: f.both() > SLOW as f32,
                picked: picked == Some(i),
            }
        });
        self.bars = bars.collect();
    }

    /// Says what the frame at `x`, 0 to 1 across the graph, was drawn for.
    pub fn look_at_frame(&mut self, x: f32) {
        let i = (x * FRAMES as f32) as usize;
        let Some(f) = self.known.frames.get(i) else {
            return;
        };
        self.frame = format!(
            "layout {:.1} ms, drawing {:.1} ms, for: {}",
            f.layout,
            f.draw,
            ruvi::clip(&f.cause, 60)
        );
        self.draw_bars(Some(i));
    }

    /// How much there is to draw, and the memory it takes.
    fn count(&mut self, m: &Value) {
        let two = |name| match m.get(name).map_or(&[][..], Value::items) {
            [a, b] => Some((a.as_f64()?, b.as_f64()?)),
            _ => None,
        };
        let row = |name: &str, text: String| Row {
            name: name.into(),
            text,
            ..Row::default()
        };
        let mut all = Vec::new();
        if let Some((w, h)) = two("size") {
            self.window = format!("{w:.0} × {h:.0}");
            all.push(row("Window", self.window.clone()));
        }
        for (name, what) in [("Boxes", "boxes"), ("Labels", "texts")] {
            if let Some((shown, room)) = two(what) {
                all.push(row(name, format!("{shown} shown, room for {room}")));
            }
        }
        if m.num("memory") > 0.0 {
            all.push(row("Memory", ruvi::fmt::bytes(m.num("memory") as u64)));
        }
        if !all.is_empty() {
            self.counts = all;
        }
    }

    pub fn clear_work(&mut self) {
        self.known.work.clear();
        self.known.frames.clear();
        self.work.clear();
        self.bars.clear();
        self.causes.clear();
        self.frame.clear();
        (self.typical, self.most, self.slowest, self.late) = Default::default();
    }

    // Problems

    pub fn list_issues(&mut self) {
        let k = &self.known;
        let hint = |i: &Value| i.text("level") == "hint";
        self.hints = k.issues.iter().filter(|i| hint(i)).count();
        let errors = k.faults.iter().filter(|f| f.error).count();
        self.problems = k.issues.len() - self.hints + errors;
        let query = ruvi::Query::new(&self.find_issue);
        let all = k.issues.iter().filter(|i| match self.level.as_str() {
            "problems" => !hint(i),
            "hints" => hint(i),
            _ => true,
        });
        let all = all.filter(|i| query.any([i.text("message"), i.text("kind"), i.text("place")]));
        let list = all.map(|i| {
            let times = i.num("times");
            Row {
                id: i.num("n") as usize,
                name: i.text("kind").into(),
                text: i.text("message").into(),
                note: if times > 1.0 { format!("{times} times") } else { String::new() },
                color: match i.text("level") {
                    "error" => BAD,
                    "warning" => WARN,
                    _ => QUIET,
                },
                path: i.text("place").into(),
                kind: i.text("level").into(),
                ..Row::default()
            }
        });
        // The worst come first, so these are the ones to start with.
        let mut list: Vec<Row> = list.collect();
        self.more_issues = list.len().saturating_sub(Self::ISSUES_MAX);
        list.truncate(Self::ISSUES_MAX);
        self.issues = list;
    }

    /// Shows the element a problem is about.
    pub fn pick_issue(&mut self, i: usize) {
        let n = self.issues[i].id;
        if n > 0 {
            self.open("elements");
            self.pick_element(n);
            self.show_picked();
        }
    }

    pub fn open_issue(&mut self, i: usize) {
        self.edit_at(&self.issues[i].path.clone());
    }

    pub fn copy_issue(&mut self, i: usize) {
        let r = &self.issues[i];
        let text = format!("{}[{}]: {}\n  at {}", r.kind, r.name, r.text, r.path);
        self.copied(text, "The problem");
    }

    /// What is wrong with the build, with the code it is about.
    fn list_faults(&mut self) {
        let mut all = Vec::new();
        for (i, f) in self.known.faults.iter().enumerate() {
            let line = |kind: &str, name: String, text: String| Row {
                id: i,
                kind: kind.into(),
                name,
                text,
                ..Row::default()
            };
            let mut head = line("head", f.message.clone(), f.place());
            head.note = match (f.crash, f.code.as_str()) {
                (true, _) => "crash".into(),
                (_, "") if f.error => "error".into(),
                (_, "") => "warning".into(),
                (_, code) => code.into(),
            };
            head.color = if f.error { BAD } else { WARN };
            all.push(head);
            // The code of the first ones; a list of many is long enough.
            for l in f.excerpt().into_iter().filter(|_| i < 12) {
                let text = ruvi::clip(&l.text, 200);
                all.push(Row {
                    picked: l.here,
                    ..line("code", l.number.to_string(), text)
                });
            }
            let notes = f.notes.iter().flat_map(|n| rows::lines(n, 400));
            all.extend(notes.take(12).map(|n| line("note", String::new(), n)));
        }
        if all.len() > FAULT_LINES {
            all.truncate(FAULT_LINES - 1);
            all.push(Row {
                kind: "note".into(),
                text: "There is more; the Output tab has all of it.".into(),
                ..Row::default()
            });
        }
        self.faults = all;
        self.list_issues();
    }

    /// Opens the file of the fault in line `i`.
    pub fn open_fault(&mut self, i: usize) {
        let f = &self.known.faults[self.faults[i].id];
        if !f.file.is_empty() {
            let at = format!("{}:{}:{}", f.path.display(), f.line, f.col);
            self.edit_at(&at);
        }
    }

    pub fn copy_fault(&mut self, i: usize) {
        let text = self.known.faults[self.faults[i].id].text();
        self.copied(text, "The error");
    }

    // Network

    pub fn list_requests(&mut self) {
        let query = ruvi::Query::new(&self.find_request);
        let all = self.known.requests.iter().enumerate().rev();
        let all = all.filter(|(_, r)| query.any([r.url.as_str(), &r.method]));
        let list = all.map(|(i, r)| {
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
                text: ruvi::clip(&r.url, 160),
                note,
                path: match &r.answer {
                    Some(a) if a.num("size") > 0.0 => ruvi::fmt::bytes(a.num("size") as u64),
                    _ => String::new(),
                },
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
            let body = m.text("body");
            let json = Value::parse(body).filter(|_| body.starts_with(['{', '[']));
            text.push((json.map_or(body.to_string(), |v| rows::pretty(&v)), false));
        };
        part("Sent", &r.sent);
        match &r.answer {
            None => {}
            Some(a) if !a.text("error").is_empty() => part(a.text("error"), a),
            Some(a) => part(&format!("Answered {}", a.num("status")), a),
        }
        for (text, title) in text {
            self.request_text.extend(rows::lines(&text, 100).into_iter().map(|text| Row {
                text,
                color: if title { BUSY } else { QUIET },
                ..Row::default()
            }));
        }
    }

    fn asked(&self) -> Option<&Request> {
        self.known.requests.get(self.request.checked_sub(1)?)
    }

    pub fn copy_curl(&mut self) {
        if let Some(text) = self.asked().map(|r| rows::curl(&r.sent)) {
            self.copied(text, "The request, for curl,");
        }
    }

    pub fn copy_answer(&mut self) {
        let answer = self.asked().and_then(|r| r.answer.as_ref());
        if let Some(text) = answer.map(|a| a.text("body").to_string()) {
            self.copied(text, "The answer");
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
        let old = self.known.rules.len().saturating_sub(Self::RULES_MAX);
        self.known.rules.drain(..old);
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
        self.known.output.clear();
    }
}

impl Frame {
    fn both(&self) -> f32 {
        self.layout + self.draw
    }
}

/// How long something took, if that was measured.
fn time(ms: f64) -> String {
    if ms > 0.0 { format!("{ms:.1} ms") } else { String::new() }
}

fn add_work(all: &mut Vec<Work>, what: &str, ms: f64) {
    match all.iter_mut().find(|w| w.what == what) {
        Some(w) => {
            w.times += 1;
            w.total += ms;
            w.worst = w.worst.max(ms);
        }
        None => all.push(Work {
            what: what.into(),
            times: 1,
            total: ms,
            worst: ms,
        }),
    }
}

/// The text of one of the app's files.
fn source<'s>(all: &'s HashMap<String, String>, file: &str) -> &'s str {
    all.get(file).map_or("", String::as_str)
}

/// What an element is given, in a few words: `label="Save" @click`.
fn summary(source: &str, e: &Element) -> String {
    let all = edit::attributes(source, e.line, e.col).into_iter();
    let short = |(name, value): (String, String)| match name.as_str() {
        "class" => None,
        _ if name.starts_with('@') || value.is_empty() => Some(name),
        _ => Some(format!("{name}=\"{}\"", ruvi::clip(&value, 40))),
    };
    all.filter_map(short).collect::<Vec<_>>().join("  ")
}

fn edges(sides: Option<&Value>) -> Edges {
    let sides = sides.map_or(&[][..], Value::items);
    let side = |i: usize| sides.get(i).map_or("0".into(), Value::to_string);
    Edges {
        top: side(0),
        right: side(1),
        bottom: side(2),
        left: side(3),
    }
}
