//! All of the client's state: the connection, the tree, the tabs and the open
//! tab's editor and grid. Slow work runs in the background and comes back in
//! `on_background`.

use crate::db::{self, Answer, Driver, Kind, Security, Stop, Table, Target, Value};
use crate::page::{Page, PAGE};
use crate::{export, saved, sql};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Columns the grid has room for; more are left out, and the footer says so.
pub const COLUMNS: usize = 40;
/// The most rows an export asks for.
const EXPORT: usize = 1_000_000;

#[derive(ruvi::Item)]
pub struct Place {
    pub name: String,
    pub note: String,
}

/// A line of the tree: a database, a table or a column.
#[derive(ruvi::Item)]
pub struct Node {
    pub label: String,
    pub note: String,
    pub icon: usize,
    pub level: f32,
    pub open: bool,
    /// Its table in `tables`.
    pub table: usize,
}

#[derive(ruvi::Item)]
pub struct TabItem {
    pub label: String,
    pub open: bool,
    pub query: bool,
    /// It has edits that are not saved.
    pub edited: bool,
}

#[derive(ruvi::Item)]
pub struct Column {
    pub name: String,
    pub width: f32,
    pub key: bool,
    pub sorted: bool,
    pub down: bool,
}

#[derive(ruvi::Item)]
pub struct Line {
    pub number: String,
    pub added: bool,
    pub deleted: bool,
    #[ruvi(max = 40)]
    pub cells: Vec<Cell>,
}

#[derive(ruvi::Item)]
pub struct Cell {
    pub text: String,
    pub width: f32,
    pub null: bool,
    pub right: bool,
    pub edited: bool,
    pub at: bool,
}

#[derive(ruvi::Item)]
pub struct HintItem {
    pub text: String,
    pub note: String,
}

#[derive(ruvi::Item)]
pub struct Past {
    pub sql: String,
}

/// An open connection. One statement runs at a time.
#[derive(Clone)]
struct Link {
    driver: Arc<Mutex<Box<dyn Driver>>>,
    stop: Stop,
}

/// What came back from the background, and for which page.
enum Done {
    Tested(db::Result<usize>),
    Opened(Box<Target>, db::Result<(Link, Vec<Table>)>),
    Tables(db::Result<Vec<Table>>),
    /// The answer of the last statement with rows, how many ran, and the time.
    Ran(usize, db::Result<Answer>, usize, Duration, bool),
    Counted(usize, db::Result<Answer>),
    Applied(usize, db::Result<usize>),
    Defined(String, db::Result<String>),
    Exported(Result<String, String>),
}

/// What to do once the question about lost edits is answered with yes.
#[derive(Clone, Copy, PartialEq)]
enum Next {
    Close(usize),
    Reload,
    Disconnect,
    Quit,
}

#[derive(ruvi::Store)]
pub struct Client {
    // Connections.
    #[ruvi(max = 40)]
    pub places: Vec<Place>,
    pub connected: bool,
    /// The open connection's name, and what it is.
    pub name: String,
    pub what: String,
    pub form: bool,
    pub form_mysql: bool,
    pub form_name: String,
    pub form_file: String,
    pub form_host: String,
    pub form_port: String,
    pub form_user: String,
    pub form_password: String,
    pub form_database: String,
    #[ruvi(default = "checked")]
    pub form_security: String,
    pub form_note: String,
    pub form_error: bool,
    /// Asks for a saved connection's password.
    pub asking: bool,
    pub password: String,

    // The tree.
    pub find: String,
    pub nodes: Vec<Node>,
    #[ruvi(default = 270.0)]
    pub tree_width: f32,

    // Tabs.
    #[ruvi(max = 24)]
    pub tabs: Vec<TabItem>,
    pub open: usize,
    /// The open tab is a table; else a query.
    pub is_table: bool,

    // The editor.
    pub text: String,
    pub caret: ruvi::Sel,
    #[ruvi(max = 8)]
    pub hints: Vec<HintItem>,
    pub hinting: bool,
    pub hint: usize,
    #[ruvi(default = 240.0)]
    pub editor_height: f32,

    // The grid.
    #[ruvi(max = 40)]
    pub columns: Vec<Column>,
    pub lines: Vec<Line>,
    pub grid_width: f32,
    pub filter: String,
    /// The chosen cell: its column, and its value being edited.
    pub picked: bool,
    pub cell_name: String,
    pub cell: String,
    pub cell_note: String,
    pub editable: bool,
    pub menu: bool,
    pub changes: usize,
    /// "1 to 500", and what else there is to say below the grid.
    pub range: String,
    pub note: String,
    pub error: String,
    pub busy: bool,
    pub before: bool,
    pub more: bool,

    // Dialogs.
    pub reviewing: bool,
    pub review: String,
    pub sure: bool,
    pub sure_text: String,
    pub losing: bool,
    pub history: bool,
    pub past: Vec<Past>,
    pub exporting: bool,
    #[ruvi(default = "csv")]
    pub format: String,
    pub export_file: String,
    pub export_error: String,
    pub toast: bool,
    pub toast_text: String,

    /// The user's own folder, which `~/` stands for. Without one (in tests)
    /// it stands for nothing, so nothing gets written there.
    #[ruvi(skip)]
    pub home: Option<PathBuf>,
    /// A table to open once connected.
    #[ruvi(skip)]
    pub first: Option<String>,
    #[ruvi(skip)]
    folder: Option<PathBuf>,
    #[ruvi(skip)]
    saved: Vec<Target>,
    #[ruvi(skip)]
    target: Target,
    /// The saved connection whose password is asked for.
    #[ruvi(skip)]
    wanted: usize,
    #[ruvi(skip)]
    link: Option<Link>,
    #[ruvi(skip)]
    tables: Vec<Table>,
    /// The open tables and databases of the tree.
    #[ruvi(skip)]
    unfolded: Vec<String>,
    #[ruvi(skip)]
    pages: Vec<Page>,
    #[ruvi(skip)]
    last_id: usize,
    #[ruvi(skip)]
    ran: Vec<String>,
    /// Statements that wait for a "yes".
    #[ruvi(skip)]
    waiting: Vec<String>,
    #[ruvi(skip)]
    next: Option<Next>,
    #[ruvi(skip)]
    hint_from: usize,
    /// The last click on a tree line, to tell a double one.
    #[ruvi(skip)]
    clicked: Option<(usize, Instant)>,
    #[ruvi(skip)]
    work: ruvi::Background<(usize, Done)>,
    /// Which connection the work was for: what comes late is dropped.
    #[ruvi(skip)]
    session: usize,
}

// Connections.
impl Client {
    /// Reads what was saved in `folder`, and saves there from now on.
    pub fn load(&mut self, folder: Option<PathBuf>) {
        if let Some(f) = &folder {
            self.saved = saved::connections(f);
            self.ran = saved::history(f);
        }
        self.folder = folder;
        self.list_places();
    }

    fn path(&self, typed: &str) -> String {
        match (typed.trim().strip_prefix("~/"), &self.home) {
            (Some(rest), Some(home)) => home.join(rest).display().to_string(),
            _ => typed.trim().into(),
        }
    }

    fn list_places(&mut self) {
        let place = |t: &Target| Place {
            name: t.name.clone(),
            note: where_is(t),
        };
        self.places = self.saved.iter().map(place).collect();
    }

    fn save_places(&mut self) {
        if let Some(f) = &self.folder {
            if let Err(e) = saved::save_connections(f, &self.saved) {
                self.say(format!("The connections could not be saved: {e}"));
            }
        }
        self.list_places();
    }

    pub fn new_place(&mut self) {
        self.form = true;
        self.form_note.clear();
        self.form_error = false;
        self.form_password.clear();
        if self.form_host.is_empty() {
            self.form_host = "localhost".into();
            self.form_port = "3306".into();
        }
        ruvi::focus(if self.form_mysql { "client.form_host" } else { "client.form_file" });
    }

    pub fn choose_kind(&mut self, mysql: bool) {
        self.form_mysql = mysql;
        self.form_note.clear();
        self.new_place();
    }

    /// The connection in the form, or what is wrong with it.
    fn read_form(&self) -> Result<Target, String> {
        let mut t = Target {
            name: self.form_name.trim().into(),
            ..Target::default()
        };
        if self.form_mysql {
            t.kind = Kind::Mysql;
            t.host = self.form_host.trim().into();
            t.port = self.form_port.trim().parse().map_err(|_| "The port is a number, like 3306.")?;
            t.user = self.form_user.trim().into();
            t.database = self.form_database.trim().into();
            t.security = Security::of(&self.form_security);
            if t.host.is_empty() {
                return Err("Enter the server's host.".into());
            }
        } else {
            t.file = self.path(&self.form_file);
            if t.file.is_empty() {
                return Err("Enter the path of a database file.".into());
            }
        }
        if t.name.is_empty() {
            t.name = match t.kind {
                Kind::Sqlite => file_name(&t.file),
                Kind::Mysql if t.database.is_empty() => t.host.clone(),
                Kind::Mysql => format!("{} on {}", t.database, t.host),
            };
        }
        Ok(t)
    }

    pub fn test_form(&mut self) {
        match self.read_form() {
            Err(e) => self.form_says(e, true),
            Ok(t) => {
                self.form_says("Connecting…".into(), false);
                self.busy = true;
                let password = self.form_password.clone();
                self.start(move || Done::Tested(db::open(&t, &password).and_then(|mut d| Ok(d.tables()?.len()))));
            }
        }
    }

    pub fn connect_form(&mut self) {
        match self.read_form() {
            Err(e) => self.form_says(e, true),
            Ok(t) => {
                self.form_says("Connecting…".into(), false);
                let password = self.form_password.clone();
                self.connect(t, password);
            }
        }
    }

    fn form_says(&mut self, note: String, error: bool) {
        self.form_note = note;
        self.form_error = error;
    }

    /// Opens saved connection `i`, after asking for the password if it has one.
    pub fn open_place(&mut self, i: usize) {
        let Some(t) = self.saved.get(i).cloned() else { return };
        self.wanted = i;
        self.password.clear();
        if t.kind == Kind::Mysql && !t.no_password {
            self.asking = true;
            ruvi::focus("client.password");
        } else {
            self.connect(t, String::new());
        }
    }

    pub fn use_password(&mut self) {
        self.asking = false;
        let password = std::mem::take(&mut self.password);
        if let Some(t) = self.saved.get(self.wanted).cloned() {
            self.connect(t, password);
        }
    }

    pub fn forget_place(&mut self, i: usize) {
        if i < self.saved.len() {
            self.saved.remove(i);
            self.save_places();
        }
    }

    /// Opens a connection; its tables come later.
    pub fn connect(&mut self, mut target: Target, password: String) {
        target.no_password = password.is_empty();
        self.busy = true;
        self.error.clear();
        self.start(move || {
            let open = || {
                let mut driver = db::open(&target, &password)?;
                let tables = driver.tables()?;
                let stop = driver.stop();
                let driver = Arc::new(Mutex::new(driver));
                Ok((Link { driver, stop }, tables))
            };
            let result = open();
            Done::Opened(Box::new(target), result)
        });
    }

    fn opened(&mut self, target: Target, result: db::Result<(Link, Vec<Table>)>) {
        let (link, tables) = match result {
            Ok(r) => r,
            Err(e) if self.form => return self.form_says(e, true),
            Err(e) => {
                // It may have got a password since: ask next time.
                if e.starts_with("Access denied") {
                    let all = self.saved.iter_mut();
                    all.filter(|t| t.name == target.name).for_each(|t| t.no_password = false);
                }
                return self.error = e;
            }
        };
        self.form = false;
        self.form_password.clear();
        self.name = target.name.clone();
        self.what = where_is(&target);
        self.saved.retain(|t| t.name != target.name);
        self.saved.insert(0, target.clone());
        self.save_places();
        self.target = target;
        self.link = Some(link);
        self.connected = true;
        self.take_tables(tables);
        self.new_query();
        let first = self.first.take();
        if let Some(i) = first.and_then(|n| self.tables.iter().position(|t| t.name == n)) {
            self.open_table(i);
        }
    }

    pub fn disconnect(&mut self) {
        if self.ask_about_edits(Next::Disconnect, None) {
            return;
        }
        self.stop();
        self.session += 1;
        self.link = None;
        self.connected = false;
        self.busy = false;
        self.tables.clear();
        self.unfolded.clear();
        self.nodes.clear();
        self.pages.clear();
        self.find.clear();
        self.show_open();
    }

    /// Runs `work` in the background, for this connection.
    fn start(&self, work: impl FnOnce() -> Done + Send + 'static) {
        let session = self.session;
        self.work.run(move || (session, work()));
    }

    /// The same, with the connection's driver.
    fn ask(&mut self, work: impl FnOnce(&mut dyn Driver) -> Done + Send + 'static) {
        let Some(link) = self.link.clone() else { return };
        self.busy = true;
        self.start(move || {
            // A panic in a driver must not lock the others out.
            let mut driver = link.driver.lock().unwrap_or_else(|e| e.into_inner());
            work(&mut **driver)
        });
    }

    /// Stops the statement that runs.
    pub fn stop(&mut self) {
        if let Some(link) = self.link.as_ref().filter(|_| self.busy) {
            // It may have to connect again to say so.
            let stop = link.stop.clone();
            std::thread::spawn(move || stop());
        }
    }

    pub fn on_background(&mut self) {
        while let Some((session, done)) = self.work.take() {
            if session != self.session {
                continue;
            }
            self.busy = false;
            match done {
                Done::Tested(Ok(n)) => self.form_says(format!("It works: {n} tables and views."), false),
                Done::Tested(Err(e)) => self.form_says(e, true),
                Done::Opened(target, result) => self.opened(*target, result),
                Done::Tables(Ok(tables)) => self.take_tables(tables),
                Done::Tables(Err(e)) => self.say(e),
                Done::Ran(id, result, n, took, schema) => self.ran(id, result, n, took, schema),
                Done::Counted(id, result) => self.counted(id, result),
                Done::Applied(id, result) => self.applied(id, result),
                Done::Defined(name, Ok(text)) => self.add_page(Page::query(name, text)),
                Done::Exported(Ok(note)) => {
                    self.exporting = false;
                    self.say(note);
                }
                Done::Exported(Err(e)) => self.export_error = e,
                Done::Defined(_, Err(e)) => self.say(e),
            }
        }
    }

    fn say(&mut self, text: impl Into<String>) {
        self.toast_text = text.into();
        self.toast = true;
    }
}

// The tree.
impl Client {
    pub fn refresh(&mut self) {
        self.ask(|d| Done::Tables(d.tables()));
    }

    fn take_tables(&mut self, tables: Vec<Table>) {
        // One database is open from the start.
        if let Some(t) = tables.first().filter(|t| tables.iter().all(|o| o.schema == t.schema)) {
            self.unfolded.push(t.schema.clone());
        }
        // Open tables know their columns from here.
        for p in &mut self.pages {
            if let Some(t) = &mut p.table {
                if let Some(new) = tables.iter().find(|n| n.schema == t.schema && n.name == t.name) {
                    *t = new.clone();
                }
            }
        }
        self.tables = tables;
        self.grow();
    }

    /// Rebuilds the tree's lines.
    pub fn grow(&mut self) {
        let find = self.find.trim().to_lowercase();
        let mut nodes = Vec::new();
        let mut schema = None;
        for (i, t) in self.tables.iter().enumerate() {
            if !find.is_empty() && !t.name.to_lowercase().contains(&find) {
                continue;
            }
            let in_schema = !t.schema.is_empty();
            if in_schema && schema != Some(&t.schema) {
                schema = Some(&t.schema);
                nodes.push(Node {
                    label: t.schema.clone(),
                    note: String::new(),
                    icon: 0,
                    level: 0.0,
                    open: !find.is_empty() || self.unfolded.contains(&t.schema),
                    table: i,
                });
            }
            if in_schema && find.is_empty() && !self.unfolded.contains(&t.schema) {
                continue;
            }
            let level = in_schema as usize as f32;
            let open = self.unfolded.contains(&t.path(Kind::Mysql));
            nodes.push(Node {
                label: t.name.clone(),
                note: String::new(),
                icon: 1 + t.view as usize,
                level,
                open,
                table: i,
            });
            for f in t.fields.iter().filter(|_| open) {
                nodes.push(Node {
                    label: f.name.clone(),
                    note: f.kind.to_lowercase(),
                    icon: 4 - f.key as usize,
                    level: level + 1.0,
                    open: false,
                    table: i,
                });
            }
        }
        self.nodes = nodes;
    }

    pub fn fold(&mut self, i: usize) {
        let Some(n) = self.nodes.get(i) else { return };
        let t = &self.tables[n.table];
        let path = match n.icon {
            0 => t.schema.clone(),
            1 | 2 => t.path(Kind::Mysql),
            _ => return,
        };
        match self.unfolded.iter().position(|p| *p == path) {
            Some(k) => drop(self.unfolded.remove(k)),
            None => self.unfolded.push(path),
        }
        self.grow();
    }

    /// A click on a table opens it, on a database unfolds it, and a double
    /// click on a column writes its name in the editor.
    pub fn pick_node(&mut self, i: usize) {
        let Some(n) = self.nodes.get(i) else { return };
        let (icon, table, name) = (n.icon, n.table, n.label.clone());
        let now = Instant::now();
        let twice = matches!(self.clicked, Some((k, t)) if k == i && now - t < Duration::from_millis(400));
        self.clicked = Some((i, now));
        match icon {
            0 => self.fold(i),
            1 | 2 => self.open_table(table),
            _ if twice && !self.is_table => self.write(&name),
            _ => {}
        }
    }

    pub fn open_table(&mut self, table: usize) {
        let Some(t) = self.tables.get(table).cloned() else { return };
        let same = |p: &Page| p.table.as_ref().is_some_and(|o| o.schema == t.schema && o.name == t.name);
        if let Some(i) = self.pages.iter().position(same) {
            return self.show_tab(i);
        }
        self.add_page(Page::of(t));
        self.reload();
    }

    /// Shows the statement that made the open table, in a tab of its own.
    pub fn define(&mut self) {
        let Some(t) = self.page().and_then(|p| p.table.clone()) else { return };
        let title = format!("{} definition", t.name);
        self.ask(move |d| Done::Defined(title, d.definition(&t)));
    }
}

// Tabs.
impl Client {
    fn page(&self) -> Option<&Page> {
        self.pages.get(self.open)
    }

    pub fn new_query(&mut self) {
        let n = self.pages.iter().filter(|p| p.table.is_none()).count();
        self.add_page(Page::query(format!("Query {}", n + 1), String::new()));
        ruvi::focus("client.text");
    }

    fn add_page(&mut self, mut page: Page) {
        if self.pages.len() == Client::TABS_MAX {
            return self.say("Too many tabs are open. Close one first.");
        }
        self.keep_open();
        self.last_id += 1;
        page.id = self.last_id;
        self.pages.push(page);
        self.open = self.pages.len() - 1;
        self.show_open();
    }

    pub fn show_tab(&mut self, i: usize) {
        if i < self.pages.len() {
            self.keep_open();
            self.open = i;
            self.show_open();
            if !self.is_table {
                ruvi::focus("client.text");
            }
        }
    }

    /// Puts what the window holds of the open tab back in its page.
    fn keep_open(&mut self) {
        if let Some(p) = self.pages.get_mut(self.open) {
            p.text = std::mem::take(&mut self.text);
            p.caret = self.caret;
            p.filter = std::mem::take(&mut self.filter);
        }
    }

    pub fn close_tab(&mut self, i: usize) {
        if i >= self.pages.len() || self.ask_about_edits(Next::Close(i), Some(i)) {
            return;
        }
        self.keep_open();
        self.pages.remove(i);
        if self.open > i || self.open == self.pages.len() {
            self.open = self.open.saturating_sub(1);
        }
        self.show_open();
    }

    pub fn close_open(&mut self) {
        self.close_tab(self.open);
    }

    /// The window is closing: true if that has to wait for an answer.
    pub fn asks_to_quit(&mut self) -> bool {
        self.ask_about_edits(Next::Quit, None)
    }

    /// Asks before edits get lost, in one tab or in any. True if it does.
    fn ask_about_edits(&mut self, next: Next, tab: Option<usize>) -> bool {
        let mut pages = self.pages.iter().enumerate();
        self.losing = pages.any(|(i, p)| tab.is_none_or(|t| t == i) && !p.changes().is_empty());
        self.next = self.losing.then_some(next);
        self.losing
    }

    /// Yes: the edits go, then what was asked for happens.
    pub fn lose_edits(&mut self) {
        let next = self.next.take();
        let one = match next {
            Some(Next::Close(i)) => Some(i),
            Some(Next::Reload) => Some(self.open),
            _ => None,
        };
        for (i, p) in self.pages.iter_mut().enumerate() {
            if one.is_none_or(|k| k == i) {
                p.revert();
            }
        }
        match next {
            Some(Next::Close(i)) => self.close_tab(i),
            Some(Next::Reload) => self.reload(),
            Some(Next::Disconnect) => self.disconnect(),
            Some(Next::Quit) => ruvi::exit(),
            None => {}
        }
    }

    /// Fills the window from the open page.
    fn show_open(&mut self) {
        self.hinting = false;
        self.menu = false;
        let p = self.pages.get(self.open).cloned().unwrap_or_default();
        self.is_table = p.table.is_some();
        self.text = p.text;
        self.caret = p.caret;
        self.filter = p.filter;
        self.show_grid();
    }

    fn list_tabs(&mut self) {
        let tab = |(i, p): (usize, &Page)| TabItem {
            label: p.title.clone(),
            open: i == self.open,
            query: p.table.is_none(),
            edited: !p.changes().is_empty(),
        };
        self.tabs = self.pages.iter().enumerate().map(tab).collect();
    }
}

// The editor.
impl Client {
    /// Offers what could come next, after each letter.
    pub fn typed(&mut self) {
        let caret = self.caret.caret;
        let (from, hints) = match self.caret.is_empty() {
            true => sql::complete(&self.text, caret, &self.tables, self.target.kind),
            false => (0, Vec::new()),
        };
        self.hint_from = from;
        self.hint = 0;
        self.hinting = !hints.is_empty();
        let item = |h: sql::Hint| HintItem {
            text: h.text,
            note: h.note,
        };
        self.hints = hints.into_iter().map(item).collect();
    }

    /// Up and down go through the hints while there are any.
    pub fn move_hint(&mut self, down: bool) -> bool {
        let n = self.hints.len();
        if self.hinting && n > 0 {
            self.hint = (self.hint + if down { 1 } else { n - 1 }) % n;
        }
        self.hinting
    }

    pub fn close_hints(&mut self) -> bool {
        std::mem::take(&mut self.hinting)
    }

    pub fn enter(&mut self) -> bool {
        let used = self.hinting;
        if used {
            self.take_hint(self.hint);
        }
        used
    }

    /// A click below the last line is meant for the text.
    pub fn to_editor(&mut self) {
        self.caret = ruvi::Sel::at(self.text.len());
        ruvi::focus("client.text");
    }

    /// Tab takes a hint, or goes in by two spaces.
    pub fn tab(&mut self) {
        if !self.enter() {
            self.write("  ");
        }
    }

    pub fn take_hint(&mut self, i: usize) {
        self.hinting = false;
        if let Some(h) = self.hints.get(i) {
            let text = h.text.clone();
            self.caret.anchor = self.hint_from;
            self.write(&text);
        }
        ruvi::focus("client.text");
    }

    fn write(&mut self, text: &str) {
        ruvi::edit::insert(&mut self.text, &mut self.caret, text, 0, true);
        ruvi::focus("client.text");
    }

    /// Runs what is selected, or the statement the caret is in.
    pub fn run(&mut self) {
        let (a, b) = self.caret.range();
        let kind = self.target.kind;
        let text = match self.text.get(a..b) {
            Some(s) if !s.trim().is_empty() => s,
            _ => match sql::statement_at(&self.text, self.caret.caret, kind) {
                Some(r) => &self.text[r],
                None => return self.say("There is no statement to run."),
            },
        };
        let all = sql::statements(text, kind).into_iter().map(|r| text[r].to_string());
        self.run_these(all.collect());
    }

    pub fn run_all(&mut self) {
        let all = sql::statements(&self.text, self.target.kind).into_iter();
        self.run_these(all.map(|r| self.text[r].to_string()).collect());
    }

    fn run_these(&mut self, all: Vec<String>) {
        self.hinting = false;
        if self.busy || self.is_table || all.is_empty() {
            return;
        }
        match all.iter().find(|s| sql::hits_every_row(s, self.target.kind)) {
            Some(s) => {
                self.sure_text = clip(s, 300);
                self.sure = true;
                self.waiting = all;
            }
            None => self.go(all),
        }
    }

    pub fn run_waiting(&mut self) {
        let all = std::mem::take(&mut self.waiting);
        self.go(all);
    }

    fn go(&mut self, all: Vec<String>) {
        let Some(id) = self.page().map(|p| p.id) else { return };
        for s in &all {
            if let Err(e) = saved::remember(self.folder.as_deref(), &mut self.ran, s) {
                self.say(format!("The history could not be saved: {e}"));
            }
        }
        self.error.clear();
        self.note = "Running…".into();
        ruvi::focus("client.text");
        let kind = self.target.kind;
        self.ask(move |d| {
            let start = Instant::now();
            let (mut shown, mut changed, n) = (None, 0, all.len());
            let mut schema = false;
            for (i, s) in all.iter().enumerate() {
                match d.run(s, PAGE) {
                    Ok(a) => {
                        schema |= sql::changes_schema(s, kind);
                        changed += a.changed;
                        if !a.columns.is_empty() {
                            shown = Some(a);
                        }
                    }
                    Err(e) => {
                        let e = match n {
                            1 => e,
                            _ => format!("Statement {} of {n}: {e}", i + 1),
                        };
                        return Done::Ran(id, Err(e), i, start.elapsed(), schema);
                    }
                }
            }
            let mut answer = shown.unwrap_or_default();
            answer.changed = changed;
            Done::Ran(id, Ok(answer), n, start.elapsed(), schema)
        });
    }

    fn ran(&mut self, id: usize, result: db::Result<Answer>, n: usize, took: Duration, schema: bool) {
        if let Some(p) = self.pages.iter_mut().find(|p| p.id == id) {
            p.error.clear();
            p.note.clear();
            match result {
                Err(e) => p.error = e,
                Ok(a) => {
                    let mut notes = Vec::new();
                    if n > 1 {
                        notes.push(format!("{n} statements"));
                    }
                    if a.columns.is_empty() || a.changed > 0 {
                        let s = if a.changed == 1 { "" } else { "s" };
                        notes.push(format!("{} row{s} changed", a.changed));
                    }
                    if a.more && p.table.is_none() {
                        notes.push(format!("only the first {PAGE} rows are shown"));
                    }
                    if a.columns.len() > COLUMNS {
                        notes.push(format!("{COLUMNS} of {} columns are shown", a.columns.len()));
                    }
                    notes.push(format!("{:.0} ms", took.as_secs_f64() * 1000.0));
                    p.show(a);
                    p.note = notes.join(" · ");
                }
            }
        }
        self.show_grid();
        if schema {
            self.refresh();
        }
    }

    pub fn show_history(&mut self) {
        self.past = self.ran.iter().map(|s| Past { sql: clip(s, 100) }).collect();
        self.history = true;
    }

    /// Puts a statement that ran in the editor again.
    pub fn use_past(&mut self, i: usize) {
        self.history = false;
        let Some(s) = self.ran.get(i).cloned() else { return };
        if self.is_table || self.pages.is_empty() {
            self.new_query();
        }
        let end = self.text.len();
        self.caret = ruvi::Sel::at(end);
        let gap = if self.text.trim().is_empty() { "" } else { "\n\n" };
        self.write(&format!("{gap}{s};"));
    }
}

// The grid.
impl Client {
    /// Loads the open table's rows again.
    pub fn reload(&mut self) {
        if self.busy || self.ask_about_edits(Next::Reload, Some(self.open)) {
            return;
        }
        let kind = self.target.kind;
        let Some(p) = self.pages.get_mut(self.open) else { return };
        p.filter = self.filter.clone();
        // One more than shown, to know if there are more.
        let Some(sql) = p.select(kind, Some(PAGE + 1)) else { return };
        let id = p.id;
        self.error.clear();
        self.ask(move |d| {
            let start = Instant::now();
            Done::Ran(id, d.run(&sql, PAGE), 1, start.elapsed(), false)
        });
    }

    pub fn use_filter(&mut self) {
        if let Some(p) = self.pages.get_mut(self.open) {
            p.offset = 0;
        }
        self.reload();
    }

    pub fn turn(&mut self, forward: bool) {
        if self.busy || self.changes > 0 {
            return self.say("Save or revert your changes first.");
        }
        if let Some(p) = self.pages.get_mut(self.open) {
            p.offset = if forward { p.offset + PAGE } else { p.offset.saturating_sub(PAGE) };
        }
        self.reload();
    }

    pub fn count(&mut self) {
        let Some((id, Some(sql))) = self.page().map(|p| (p.id, p.count(self.target.kind))) else { return };
        self.ask(move |d| Done::Counted(id, d.run(&sql, 1)));
    }

    fn counted(&mut self, id: usize, result: db::Result<Answer>) {
        if let Some(p) = self.pages.iter_mut().find(|p| p.id == id) {
            match result {
                Ok(a) => p.note = a.rows.first().map_or(String::new(), |r| format!("{} rows in all", r[0])),
                Err(e) => p.error = e,
            }
        }
        self.show_grid();
    }

    /// From lowest, from highest, then unsorted again.
    pub fn sort(&mut self, c: usize) {
        if self.busy {
            return;
        }
        if self.changes > 0 {
            return self.say("Save or revert your changes first.");
        }
        let Some(p) = self.pages.get_mut(self.open) else { return };
        p.order = match p.order {
            Some((k, false)) if k == c => Some((c, true)),
            Some((k, true)) if k == c && p.table.is_some() => None,
            _ => Some((c, false)),
        };
        if p.table.is_some() {
            p.offset = 0;
            self.reload();
        } else {
            p.sort_here();
            self.show_grid();
        }
    }

    /// Drags a column's edge by `dx`.
    pub fn widen(&mut self, c: usize, dx: f32) {
        let Some(p) = self.pages.get_mut(self.open) else { return };
        let Some(w) = p.widths.get_mut(c) else { return };
        *w = (*w + dx).clamp(40.0, 900.0);
        let w = *w;
        self.columns[c].width = w;
        self.lines.iter_mut().for_each(|l| l.cells[c].width = w);
        self.grid_width = grid_width(&self.columns);
    }

    pub fn size_editor(&mut self, dy: f32) {
        self.editor_height = (self.editor_height + dy).clamp(80.0, 600.0);
    }

    pub fn size_tree(&mut self, dx: f32) {
        self.tree_width = (self.tree_width + dx).clamp(180.0, 520.0);
    }

    /// Fills the grid from the open page.
    fn show_grid(&mut self) {
        let empty = Page::default();
        let p = self.pages.get(self.open).unwrap_or(&empty);
        let is_key = |name: &str| p.table.iter().any(|t| t.keys().any(|k| k.name == name));
        let heads = p.answer.columns.iter().zip(&p.widths).take(COLUMNS).enumerate();
        self.columns = heads
            .map(|(c, (h, w))| Column {
                name: h.name.clone(),
                width: *w,
                key: is_key(&h.name),
                sorted: p.order.is_some_and(|o| o.0 == c),
                down: p.order.is_some_and(|o| o.1),
            })
            .collect();
        self.lines = (0..p.answer.rows.len()).map(|r| line(p, r)).collect();
        self.grid_width = grid_width(&self.columns);
        let (n, first) = (p.answer.rows.len(), p.offset + 1);
        self.range = match n {
            0 if p.answer.columns.is_empty() => String::new(),
            0 => "No rows".into(),
            _ => format!("{first} to {}", p.offset + n),
        };
        self.before = p.table.is_some() && p.offset > 0;
        self.more = p.table.is_some() && p.answer.more;
        self.note = p.note.clone();
        self.error = p.error.clone();
        self.changes = p.changes().len();
        self.show_cell();
        self.list_tabs();
    }

    /// Fills the value bar from the chosen cell.
    fn show_cell(&mut self) {
        let Some(p) = self.pages.get(self.open) else {
            self.picked = false;
            return;
        };
        let at = p.at.filter(|&(r, c)| r < p.answer.rows.len() && c < p.answer.columns.len());
        self.picked = at.is_some();
        let Some((r, c)) = at else { return };
        let name = &p.answer.columns[c].name;
        let value = p.value(r, c);
        self.cell_name = name.clone();
        self.cell = export::plain(value);
        let field = p.table.iter().flat_map(|t| &t.fields).find(|f| f.name == *name);
        let kind = field.map_or(String::new(), |f| f.kind.to_lowercase());
        let null = if *value == Value::Null { "NULL" } else { "" };
        self.cell_note = [kind.as_str(), null].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(" · ");
        self.editable = p.read_only().is_none() && !p.is_deleted(r) && !matches!(value, Value::Blob(_));
    }

    /// Shows one row again after an edit.
    fn show_line(&mut self, r: usize) {
        if let Some(p) = self.pages.get(self.open).filter(|p| r < p.answer.rows.len()) {
            self.lines[r] = line(p, r);
            self.changes = p.changes().len();
        }
        self.list_tabs();
    }

    pub fn pick(&mut self, r: usize, c: usize) {
        let Some(p) = self.pages.get_mut(self.open) else { return };
        let old = p.at.replace((r, c));
        if let Some((r, _)) = old {
            self.show_line(r);
        }
        self.show_line(r);
        self.show_cell();
        self.caret_in_cell();
    }

    /// Ready to type over the value.
    fn caret_in_cell(&mut self) {
        if self.editable {
            ruvi::focus_all("client.cell");
        }
    }

    pub fn open_menu(&mut self, r: usize, c: usize) {
        self.pick(r, c);
        self.menu = true;
    }

    /// Moves the chosen cell by keys.
    pub fn step(&mut self, rows: i32, cols: i32) {
        let Some((r, c)) = self.page().and_then(|p| p.at) else { return };
        let to = |at: usize, by: i32, n: usize| (at as i32 + by).clamp(0, n as i32 - 1) as usize;
        if !self.lines.is_empty() && !self.columns.is_empty() {
            self.pick(to(r, rows, self.lines.len()), to(c, cols, self.columns.len()));
        }
    }

    /// What is typed in the value bar goes in the cell at once.
    pub fn type_cell(&mut self) {
        let text = self.cell.clone();
        self.edit(|p, r, c| p.type_in(r, c, &text));
    }

    pub fn set_null(&mut self) {
        self.edit(|p, r, c| p.set(r, c, Value::Null));
        self.show_cell();
    }

    fn edit(&mut self, change: impl FnOnce(&mut Page, usize, usize)) {
        if !self.editable {
            return;
        }
        let Some(p) = self.pages.get_mut(self.open) else { return };
        let Some((r, c)) = p.at else { return };
        change(p, r, c);
        self.show_line(r);
    }

    pub fn add_row(&mut self) {
        let Some(p) = self.pages.get_mut(self.open) else { return };
        match (p.add_row(), p.read_only()) {
            (Some(r), _) => {
                self.show_grid();
                self.pick(r, 0);
            }
            (None, Some(why)) => self.say(why),
            _ => {}
        }
    }

    pub fn delete_row(&mut self) {
        let Some(p) = self.pages.get_mut(self.open) else { return };
        match (p.at, p.read_only()) {
            (_, Some(why)) => self.say(why),
            (None, _) => self.say("Choose a row first."),
            (Some((r, _)), None) => {
                p.toggle_deleted(r);
                self.show_line(r);
                self.show_cell();
            }
        }
    }

    pub fn revert(&mut self) {
        if let Some(p) = self.pages.get_mut(self.open) {
            p.revert();
        }
        self.show_grid();
    }

    /// Shows the SQL that the edits come to, before it runs.
    pub fn review_changes(&mut self) {
        let Some(p) = self.page() else { return };
        let Some(t) = &p.table else { return };
        let all: Vec<String> = p.changes().iter().map(|c| c.preview(self.target.kind, t)).collect();
        if !all.is_empty() {
            self.review = clip(&all.join("\n"), 20_000);
            self.reviewing = true;
        }
    }

    pub fn save_changes(&mut self) {
        self.reviewing = false;
        let Some(p) = self.page() else { return };
        let (Some(t), changes, id) = (p.table.clone(), p.changes(), p.id) else { return };
        if self.busy || changes.is_empty() {
            return;
        }
        self.ask(move |d| Done::Applied(id, d.apply(&t, &changes).map(|()| changes.len())));
    }

    fn applied(&mut self, id: usize, result: db::Result<usize>) {
        let Some(i) = self.pages.iter().position(|p| p.id == id) else { return };
        match result {
            Err(e) => {
                self.pages[i].error = e;
                self.show_grid();
            }
            Ok(n) => {
                self.pages[i].revert();
                self.say(format!("Saved {n} change{}.", if n == 1 { "" } else { "s" }));
                self.show_grid();
                if i == self.open {
                    self.reload();
                }
            }
        }
    }

    pub fn copy_cell(&mut self) {
        if let Some((p, (r, c))) = self.page().and_then(|p| Some((p, p.at?))) {
            ruvi::copy(export::plain(p.value(r, c)));
            self.say("Copied the value.");
        }
    }

    /// The chosen row, as "json" or "insert".
    pub fn copy_row(&mut self, how: &str) {
        let Some((p, (r, _))) = self.page().and_then(|p| Some((p, p.at?))) else { return };
        let row = Answer {
            columns: p.answer.columns.clone(),
            rows: vec![(0..p.answer.columns.len()).map(|c| p.value(r, c).clone()).collect()],
            ..Answer::default()
        };
        let kind = self.target.kind;
        ruvi::copy(match how {
            "insert" => {
                let path = p.table.as_ref().map_or("my_table".into(), |t| t.path(kind));
                export::inserts(&row, &path, kind)
            }
            _ => export::json(&row),
        });
        self.say("Copied the row.");
    }

    /// All rows shown, for a spreadsheet.
    pub fn copy_all(&mut self) {
        if let Some(p) = self.page() {
            let n = p.answer.rows.len();
            ruvi::copy(export::tsv(&p.answer));
            self.say(format!("Copied {n} rows. Paste them in a spreadsheet."));
        }
    }

    pub fn start_export(&mut self) {
        let Some(p) = self.page().filter(|p| !p.answer.columns.is_empty()) else {
            return self.say("There are no rows to export.");
        };
        let name = p.title.replace(['/', '\\', ' '], "-").to_lowercase();
        self.export_file = format!("~/{name}.{}", self.format);
        self.export_error.clear();
        self.exporting = true;
    }

    pub fn use_format(&mut self) {
        if let Some((stem, _)) = self.export_file.rsplit_once('.') {
            self.export_file = format!("{stem}.{}", self.format);
        }
    }

    /// Writes all of a table's rows, or those shown of a query, to a file.
    pub fn export(&mut self) {
        let kind = self.target.kind;
        let Some(p) = self.page() else { return };
        let (all, shown) = (p.select(kind, None), p.answer.clone());
        let path = p.table.as_ref().map_or("my_table".into(), |t| t.path(kind));
        let (file, format) = (self.path(&self.export_file), self.format.clone());
        self.export_error.clear();
        self.ask(move |d| {
            let write = || {
                let answer = match all {
                    Some(sql) => d.run(&sql, EXPORT)?,
                    None => shown,
                };
                let text = match format.as_str() {
                    "json" => export::json(&answer),
                    "sql" => export::inserts(&answer, &path, kind),
                    _ => export::csv(&answer),
                };
                write_new(&file, &text)?;
                let only = if answer.more { "only the first " } else { "" };
                Ok(format!("Wrote {only}{} rows to {file}", answer.rows.len()))
            };
            Done::Exported(write())
        });
    }
}

fn line(p: &Page, r: usize) -> Line {
    let cell = |(c, w): (usize, &f32)| {
        let v = p.value(r, c);
        let auto = p.is_new(r) && !p.is_edited(r, c);
        Cell {
            // One line, and no more than fits.
            text: if auto { "default".into() } else { clip(&v.to_string(), 120) },
            width: *w,
            null: *v == Value::Null,
            right: p.answer.columns[c].number && *v != Value::Null,
            edited: p.is_edited(r, c),
            at: p.at == Some((r, c)),
        }
    };
    Line {
        number: if p.is_new(r) { "+".into() } else { (p.offset + r + 1).to_string() },
        added: p.is_new(r),
        deleted: p.is_deleted(r),
        cells: p.widths.iter().take(COLUMNS).enumerate().map(cell).collect(),
    }
}

/// The row numbers, then the columns.
fn grid_width(columns: &[Column]) -> f32 {
    56.0 + columns.iter().map(|c| c.width).sum::<f32>()
}

/// On one line, cut after `most` characters.
fn clip(text: &str, most: usize) -> String {
    let line: String = text.chars().take(most).collect();
    let cut = line.len() < text.len();
    let line = if most <= 300 { line.replace(['\n', '\r', '\t'], " ") } else { line };
    line + if cut { "…" } else { "" }
}

fn where_is(t: &Target) -> String {
    match t.kind {
        Kind::Sqlite => format!("SQLite · {}", t.file),
        Kind::Mysql => {
            let place = match t.socket() {
                Some(path) => path.to_string(),
                None => format!("{}:{}", t.host, t.port),
            };
            let user = if t.user.is_empty() { String::new() } else { format!("{}@", t.user) };
            format!("MySQL · {user}{place}")
        }
    }
}

fn file_name(path: &str) -> String {
    let name = std::path::Path::new(path).file_name();
    name.map_or(path.into(), |n| n.to_string_lossy().into_owned())
}

/// Never over a file that is there.
fn write_new(file: &str, text: &str) -> Result<(), String> {
    use std::io::Write;
    let mut options = std::fs::OpenOptions::new();
    let mut f = options.write(true).create_new(true).open(file).map_err(|e| match e.kind() {
        std::io::ErrorKind::AlreadyExists => format!("{file} is already there. Choose another name."),
        _ => format!("{file}: {e}"),
    })?;
    f.write_all(text.as_bytes()).map_err(|e| format!("{file}: {e}"))
}
