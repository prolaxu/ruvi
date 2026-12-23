//! Turns `/proc` samples into usage: CPU per process and per core, memory,
//! load, with a short history for the charts.

use crate::sys::{self, CpuTimes, Memory, ProcStat};
use std::collections::{HashMap, VecDeque};

/// Seconds of history the charts show.
pub const HISTORY: usize = 48;

/// A process with its CPU use since the previous sample.
#[derive(Clone, Debug)]
pub struct Proc {
    pub stat: ProcStat,
    pub user: String,
    /// Percent of the whole machine.
    pub cpu: f32,
}

#[derive(Default)]
pub struct Monitor {
    users: HashMap<u32, String>,
    scanner: sys::Scanner,
    stats: Vec<ProcStat>,
    cpu_prev: Vec<CpuTimes>,
    ticks_prev: HashMap<i32, u64>,

    pub procs: Vec<Proc>,
    /// Busy percent of all CPUs, then of each core.
    pub cpu_total: f32,
    pub cores: Vec<f32>,
    pub memory: Memory,
    pub load: [f32; 3],
    pub cpu_history: VecDeque<f32>,
    pub mem_history: VecDeque<f32>,
}

impl Monitor {
    pub fn new() -> Self {
        Self {
            users: sys::users(),
            cpu_prev: sys::cpu_times(),
            ..Self::default()
        }
    }

    pub fn core_count(&self) -> usize {
        self.cores.len().max(1)
    }

    pub fn thread_count(&self) -> u64 {
        self.procs.iter().map(|p| p.stat.threads as u64).sum()
    }

    pub fn find(&self, pid: i32) -> Option<&Proc> {
        self.procs.iter().find(|p| p.stat.pid == pid)
    }

    /// Takes a new sample. CPU figures cover the time since the last one.
    pub fn sample(&mut self) {
        let cpu = sys::cpu_times();
        let (Some(now), Some(before)) = (cpu.first(), self.cpu_prev.first()) else {
            return;
        };
        let jiffies = now.total.saturating_sub(before.total);
        self.cpu_total = now.busy_since(before);
        self.cores = cpu
            .iter()
            .skip(1)
            .zip(self.cpu_prev.iter().skip(1))
            .map(|(now, before)| now.busy_since(before))
            .collect();
        self.cpu_prev = cpu;

        let mut stats = std::mem::take(&mut self.stats);
        self.scanner.scan(&mut stats);
        let mut ticks = HashMap::with_capacity(stats.len());
        self.procs.clear();
        for stat in stats.drain(..) {
            ticks.insert(stat.pid, stat.ticks);
            let used = self
                .ticks_prev
                .get(&stat.pid)
                .map_or(0, |&t| stat.ticks.saturating_sub(t));
            let cpu = if jiffies > 0 {
                (100.0 * used as f64 / jiffies as f64) as f32
            } else {
                0.0
            };
            let user = self
                .users
                .get(&stat.uid)
                .cloned()
                .unwrap_or_else(|| stat.uid.to_string());
            self.procs.push(Proc {
                stat,
                user,
                cpu: cpu.min(100.0),
            });
        }
        self.stats = stats;
        self.ticks_prev = ticks;

        self.memory = sys::memory();
        self.load = sys::load_average();
        let mem_pct = ruvi::fmt::percent(self.memory.used(), self.memory.total);
        push(&mut self.cpu_history, self.cpu_total);
        push(&mut self.mem_history, mem_pct);
    }
}

fn push(h: &mut VecDeque<f32>, v: f32) {
    if h.len() == HISTORY {
        h.pop_front();
    }
    h.push_back(v);
}
