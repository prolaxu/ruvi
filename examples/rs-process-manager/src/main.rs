//! rs-process-manager: a Linux process manager.
//!
//! The UI is in `ui/`: `app.rui` lays out the page from the components in
//! `ui/components`, and `ui/stores.rs` holds the state it shows. This file
//! keeps the app's own state (samples, filters, selection) and copies it into
//! the stores in `view()`; rui updates whatever changed.
//!
//! Keys: type to filter, Backspace / Esc to clear, ↑ ↓ to select, Delete to
//! end the selected process, Ctrl+Q to quit.

mod monitor;
mod sys;
mod view;

use monitor::{Monitor, Proc};
use rui::{Click, Control, KeyPress, NamedKey, Query, Selection, Sort, TextInput};
use std::time::Duration;
use ui::UiState;

mod ui {
    rui::include_ui!("app");
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Column {
    Name,
    Pid,
    User,
    State,
    Threads,
    Cpu,
    Memory,
}

impl Column {
    const ALL: [Column; 7] = [
        Self::Name,
        Self::Pid,
        Self::User,
        Self::State,
        Self::Threads,
        Self::Cpu,
        Self::Memory,
    ];

    /// The `col` of its `<sort-header>`; the header's id is `sort_<key>`.
    fn key(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::Pid => "pid",
            Self::User => "user",
            Self::State => "state",
            Self::Threads => "threads",
            Self::Cpu => "cpu",
            Self::Memory => "mem",
        }
    }

    /// Numbers start biggest first; text starts A to Z.
    fn descending_first(self) -> bool {
        matches!(self, Self::Cpu | Self::Memory | Self::Threads)
    }

    fn compare(self, a: &Proc, b: &Proc) -> std::cmp::Ordering {
        match self {
            Self::Name => a.stat.name.to_lowercase().cmp(&b.stat.name.to_lowercase()),
            Self::Pid => a.stat.pid.cmp(&b.stat.pid),
            Self::User => a.user.cmp(&b.user),
            Self::State => view::state_rank(a.stat.state).cmp(&view::state_rank(b.stat.state)),
            Self::Threads => a.stat.threads.cmp(&b.stat.threads),
            Self::Cpu => a.cpu.total_cmp(&b.cpu),
            Self::Memory => a.stat.rss_bytes.cmp(&b.stat.rss_bytes),
        }
    }
}

struct Toast {
    text: String,
    error: bool,
    seconds_left: u32,
}

struct ProcessManager {
    monitor: Monitor,
    my_uid: u32,
    sort: Sort<Column>,
    search: TextInput,
    only_mine: bool,
    kernel_threads: bool,
    selected: Selection<i32>,
    /// Pids of the rows shown, in order, to map clicks back to processes.
    shown: Vec<i32>,
    /// The process waiting for "End task" to be confirmed.
    confirm: Option<(i32, String)>,
    toast: Option<Toast>,
}

impl rui::App<UiState> for ProcessManager {
    fn start(&mut self, ui: &mut UiState, ctl: &mut Control) {
        ui.system.host = sys::hostname();
        ui.system.kernel = sys::kernel();
        ui.system.cpu_model = view::short_cpu_model(&sys::cpu_model());
        // Two samples a moment apart, so the first frame already shows CPU use.
        self.monitor.sample();
        std::thread::sleep(Duration::from_millis(120));
        self.sample(ui);
        ctl.every(Duration::from_secs(1));
    }

    fn tick(&mut self, ui: &mut UiState, _: &mut Control) {
        if let Some(t) = &mut self.toast {
            t.seconds_left = t.seconds_left.saturating_sub(1);
            if t.seconds_left == 0 {
                self.toast = None;
            }
        }
        self.sample(ui);
    }

    fn click(&mut self, _: &mut UiState, click: Click, _: &mut Control) {
        if let Some(key) = click.id.strip_prefix("sort_") {
            if let Some(col) = Column::ALL.into_iter().find(|c| c.key() == key) {
                self.sort.click(col, col.descending_first());
            }
            return;
        }
        match click.id {
            "proc" => {
                if let Some(&pid) = click.item.and_then(|i| self.shown.get(i)) {
                    self.selected.toggle(pid);
                }
            }
            "scope_all" => self.only_mine = false,
            "scope_mine" => self.only_mine = true,
            "toggle_kthreads" => self.kernel_threads = !self.kernel_threads,
            "end_task" => self.ask_to_end(),
            "cancel" => self.confirm = None,
            "terminate" => self.end(false),
            "kill" => self.end(true),
            _ => {}
        }
    }

    fn key(&mut self, _: &mut UiState, key: KeyPress<'_>, ctl: &mut Control) {
        if key.ctrl_char('q') {
            ctl.exit();
        } else if key.is(NamedKey::ArrowDown) || key.is(NamedKey::ArrowUp) {
            self.selected.step(&self.shown, key.is(NamedKey::ArrowDown));
        } else if key.is(NamedKey::Delete) {
            self.ask_to_end();
        } else if key.is(NamedKey::Enter) && self.confirm.is_some() {
            self.end(false);
        } else if key.is(NamedKey::Escape) {
            // Undo one thing at a time: the dialog, then the search, then the selection.
            let _ = self.confirm.take().is_some() || self.search.clear() || self.selected.clear();
        } else {
            self.search.handle(&key);
        }
    }

    /// Everything the table and banners show, from the state above.
    fn view(&self, ui: &mut UiState) {
        let rows = self.rows();
        let t = &mut ui.table;
        let selected = |p: &&Proc| self.selected.is(&p.stat.pid);
        rui::assign(&mut t.procs, rows.iter().take(ui::Table::PROCS_MAX), |p| {
            view::row(p, selected(p))
        });
        t.matching = rows.len();
        t.search = self.search.as_str().into();
        t.only_mine = self.only_mine;
        t.kernel_threads = self.kernel_threads;
        t.sort = self.sort.column.key();
        t.descending = self.sort.descending;
        t.can_end = self.selected.get().is_some();

        let n = &mut ui.notice;
        match &self.confirm {
            Some((pid, name)) => (n.pid, n.name) = (*pid, name.clone()),
            None => n.pid = 0,
        }
        match &self.toast {
            Some(t) => (n.toast, n.error) = (t.text.clone(), t.error),
            None => n.toast.clear(),
        }
    }
}

impl ProcessManager {
    fn new() -> Self {
        Self {
            monitor: Monitor::new(),
            my_uid: sys::my_uid(),
            sort: Sort::new(Column::Cpu, true),
            search: TextInput::new(40),
            only_mine: false,
            kernel_threads: false,
            selected: Selection::default(),
            shown: Vec::new(),
            confirm: None,
            toast: None,
        }
    }

    fn sample(&mut self, ui: &mut UiState) {
        self.monitor.sample();
        let monitor = &self.monitor;
        self.selected.retain(|&pid| monitor.find(pid).is_some());
        view::system(&mut ui.system, &self.monitor);
    }

    fn matches(&self, p: &Proc, q: &Query) -> bool {
        if p.stat.kernel_thread && !self.kernel_threads {
            return false;
        }
        if self.only_mine && p.stat.uid != self.my_uid {
            return false;
        }
        q.any([&*p.stat.name, &*p.user]) || p.stat.pid.to_string().starts_with(self.search.as_str())
    }

    /// The processes that pass the filters, sorted.
    fn rows(&self) -> Vec<&Proc> {
        let q = Query::new(self.search.as_str());
        let mut rows: Vec<&Proc> = self
            .monitor
            .procs
            .iter()
            .filter(|p| self.matches(p, &q))
            .collect();
        let sort = self.sort;
        rows.sort_by(|a, b| {
            // Stable tie-breaks so rows don't shuffle between refreshes.
            sort.order(sort.column.compare(a, b))
                .then_with(|| b.stat.rss_bytes.cmp(&a.stat.rss_bytes))
                .then_with(|| a.stat.pid.cmp(&b.stat.pid))
        });
        rows
    }

    fn notify(&mut self, text: String, error: bool) {
        self.toast = Some(Toast {
            text,
            error,
            seconds_left: 4,
        });
    }

    fn ask_to_end(&mut self) {
        let Some(&pid) = self.selected.get() else {
            return self.notify(
                "Select a process first: click a row or use ↑ ↓.".into(),
                true,
            );
        };
        let name = self
            .monitor
            .find(pid)
            .map_or_else(|| pid.to_string(), |p| p.stat.name.clone());
        self.confirm = Some((pid, name));
    }

    fn end(&mut self, force: bool) {
        let Some((pid, name)) = self.confirm.take() else {
            return;
        };
        let (text, error) = match sys::signal(pid, force) {
            Ok(()) if force => (format!("Killed {name} ({pid})."), false),
            Ok(()) => (format!("Asked {name} ({pid}) to quit."), false),
            Err(e) if e.raw_os_error() == Some(libc::EPERM) => (
                format!("Not allowed to end {name} ({pid}): it belongs to another user."),
                true,
            ),
            Err(e) if e.raw_os_error() == Some(libc::ESRCH) => {
                (format!("{name} ({pid}) has already exited."), false)
            }
            Err(e) => (format!("Could not end {name} ({pid}): {e}"), true),
        };
        self.notify(text, error);
    }
}

fn main() {
    if let Err(e) = rui::launch(ui::WINDOW, UiState::new(), ProcessManager::new()) {
        eprintln!("rs-process-manager: {e}");
        std::process::exit(1);
    }
}
