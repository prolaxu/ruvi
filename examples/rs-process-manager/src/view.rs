//! Copies samples into the stores as raw numbers. How they read (units,
//! colors, what shows when) is decided in the .rui files.

use crate::monitor::{Monitor, Proc, HISTORY};
use crate::ui;

/// The `system` store: the summary cards and cores.
pub fn system(s: &mut ui::System, m: &Monitor) {
    let mem = &m.memory;
    s.cpu_total = m.cpu_total;
    s.mem_used = mem.used();
    s.mem_total = mem.total;
    s.swap_used = mem.swap_used();
    s.swap_total = mem.swap_total;
    [s.load1, s.load5, s.load15] = m.load;
    s.core_count = m.core_count();
    s.uptime = crate::sys::uptime() as u64;
    s.processes = m.procs.len();
    s.threads = m.thread_count();
    ruvi::assign(&mut s.cores, m.cores.iter().enumerate(), |(n, &pct)| {
        ui::Core { n, pct }
    });
    history(&mut s.cpu_hist, &m.cpu_history);
    history(&mut s.mem_hist, &m.mem_history);
}

/// One table row.
pub fn row(p: &Proc, selected: bool) -> ui::ProcRow {
    ui::ProcRow {
        name: p.stat.name.clone(),
        pid: p.stat.pid,
        user: p.user.clone(),
        state: state_label(p.stat.state),
        threads: p.stat.threads,
        cpu: p.cpu,
        mem: p.stat.rss_bytes,
        selected,
    }
}

/// Sparkline samples, padded on the left so the newest is always on the
/// right; older bars fade.
fn history(out: &mut Vec<ui::Bar>, values: &std::collections::VecDeque<f32>) {
    let n = values.len();
    let pad = (0..HISTORY - n).map(|_| (0.0, 0.12));
    let bars = values.iter().enumerate().map(|(i, &v)| {
        let fade = if i + 1 == n {
            1.0
        } else {
            0.35 + 0.45 * i as f32 / HISTORY as f32
        };
        (v, fade)
    });
    ruvi::assign(out, pad.chain(bars), |(pct, fade)| ui::Bar { pct, fade });
}

fn state_label(s: char) -> &'static str {
    match s {
        'R' => "Running",
        'S' => "Sleeping",
        'D' => "Waiting",
        'Z' => "Zombie",
        'T' | 't' => "Stopped",
        'I' => "Idle",
        'X' | 'x' => "Dead",
        _ => "Unknown",
    }
}

/// Sort order for states: the interesting ones first.
pub fn state_rank(s: char) -> u8 {
    match s {
        'R' => 0,
        'D' => 1,
        'Z' => 2,
        'T' | 't' => 3,
        'S' => 4,
        'I' => 5,
        _ => 6,
    }
}

/// Drops the vendor noise from `/proc/cpuinfo`'s model name.
pub fn short_cpu_model(model: &str) -> String {
    let cut = model.split(" w/ ").next().unwrap_or(model);
    let cut = cut.split(" @ ").next().unwrap_or(cut);
    let words: Vec<&str> = cut
        .split_whitespace()
        .filter(|w| {
            !matches!(
                *w,
                "(R)" | "(TM)" | "CPU" | "Processor" | "Core(TM)" | "with" | "Radeon" | "Graphics"
            ) && !w.ends_with("-Core")
        })
        .map(|w| w.trim_end_matches("(R)").trim_end_matches("(TM)"))
        .collect();
    let s = words.join(" ");
    if s.chars().count() > 28 {
        s.chars().take(27).collect::<String>() + "…"
    } else {
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpu_model_names() {
        assert_eq!(
            short_cpu_model("AMD Ryzen 7 7840HS w/ Radeon 780M Graphics"),
            "AMD Ryzen 7 7840HS"
        );
        assert_eq!(
            short_cpu_model("Intel(R) Core(TM) i7-10750H CPU @ 2.60GHz"),
            "Intel i7-10750H"
        );
    }
}
