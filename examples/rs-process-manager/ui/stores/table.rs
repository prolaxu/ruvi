//! The rows shown, filled by `src/app.rs`.

use ruvi::fmt::thousands;

/// The process table: what is shown and how it is filtered and sorted.
#[derive(ruvi::Store)]
pub struct Table {
    #[ruvi(max = 250)]
    pub procs: Vec<ProcRow>,
    /// Rows that match the filters; at most `PROCS_MAX` of them are in `procs`.
    pub matching: usize,
    pub search: String,
    pub only_mine: bool,
    pub kernel_threads: bool,
    /// The sorted column's key (name, pid, user, state, threads, cpu, mem).
    #[ruvi(default = "cpu")]
    pub sort: &'static str,
    #[ruvi(default = true)]
    pub descending: bool,
    pub can_end: bool,
}

#[derive(ruvi::Item)]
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
