//! Raw values: `src/view.rs` copies samples in, and the .rui files decide how
//! they read (units, colors, what shows when).

use ruvi::fmt::percent;

/// Machine-wide numbers: the summary cards and cores.
#[derive(ruvi::Store)]
pub struct System {
    #[ruvi(default = "localhost")]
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
    #[ruvi(default = 1usize)]
    pub core_count: usize,
    /// Seconds.
    pub uptime: u64,
    pub processes: usize,
    pub threads: u64,
    #[ruvi(max = 256)]
    pub cores: Vec<Core>,
    /// The last minute of samples, oldest first.
    #[ruvi(max = 48)]
    pub cpu_hist: Vec<Bar>,
    #[ruvi(max = 48)]
    pub mem_hist: Vec<Bar>,
}

#[derive(ruvi::Item)]
pub struct Core {
    pub n: usize,
    pub pct: f32,
}

/// One sparkline bar; `fade` dims older ones.
#[derive(ruvi::Item)]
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
