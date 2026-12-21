//! What the page shows, as raw values: `main.rs` copies samples in, and the
//! .rui files decide how they read (units, colors, what shows when).

use rui::fmt::{percent, thousands};

/// Machine-wide numbers: the summary cards and cores.
#[derive(rui::Store)]
pub struct System {
    #[rui(default = "localhost")]
    pub host: String,
    pub kernel: String,
    pub cpu_model: String,
    pub cpu_total: f32,
    pub mem_used: u64,
    pub mem_total: u64,
    pub swap_used: u64,
    pub swap_total: u64,
    pub load1: f32,
    pub load5: f32,
    pub load15: f32,
    #[rui(default = 1usize)]
    pub core_count: usize,
    /// Seconds.
    pub uptime: u64,
    pub processes: usize,
    pub threads: u64,
    #[rui(max = 256)]
    pub cores: Vec<Core>,
    /// The last minute of samples, oldest first.
    #[rui(max = 48)]
    pub cpu_hist: Vec<Bar>,
    #[rui(max = 48)]
    pub mem_hist: Vec<Bar>,
}

#[derive(rui::Item)]
pub struct Core {
    pub n: usize,
    pub pct: f32,
}

/// One sparkline bar; `fade` dims older ones.
#[derive(rui::Item)]
pub struct Bar {
    pub pct: f32,
    pub fade: f32,
}

impl System {
    pub fn mem_pct(&self) -> f32 {
        percent(self.mem_used, self.mem_total)
    }

    pub fn swap_pct(&self) -> f32 {
        percent(self.swap_used, self.swap_total)
    }

    pub fn load_pct(&self) -> f32 {
        (self.load1 / self.core_count.max(1) as f32 * 100.0).min(100.0)
    }
}

/// The process table: what is shown and how it is filtered and sorted.
#[derive(rui::Store)]
pub struct Table {
    #[rui(max = 250)]
    pub procs: Vec<ProcRow>,
    /// Rows that match the filters; at most `PROCS_MAX` of them are in `procs`.
    pub matching: usize,
    pub search: String,
    pub only_mine: bool,
    pub kernel_threads: bool,
    /// The sorted column's key (name, pid, user, state, threads, cpu, mem).
    #[rui(default = "cpu")]
    pub sort: &'static str,
    #[rui(default = true)]
    pub descending: bool,
    pub can_end: bool,
}

#[derive(rui::Item)]
pub struct ProcRow {
    pub name: String,
    pub pid: i32,
    pub user: String,
    pub state: &'static str,
    pub threads: u32,
    pub cpu: f32,
    /// Resident memory in bytes.
    pub mem: u64,
    pub selected: bool,
}

impl Table {
    pub fn searching(&self) -> bool {
        !self.search.is_empty()
    }

    pub fn empty(&self) -> bool {
        self.procs.is_empty()
    }

    pub fn count(&self) -> String {
        let all = thousands(self.matching as u64);
        if self.matching > self.procs.len() {
            format!("Showing {} of {all}", self.procs.len())
        } else {
            all
        }
    }
}

/// The "End task?" confirmation and the short notice after an action.
#[derive(rui::Store)]
pub struct Notice {
    /// The process being confirmed; 0 when none.
    pub pid: i32,
    pub name: String,
    pub toast: String,
    pub error: bool,
}

impl Notice {
    pub fn confirming(&self) -> bool {
        self.pid > 0
    }

    pub fn has_toast(&self) -> bool {
        !self.toast.is_empty()
    }
}
