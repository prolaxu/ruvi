//! Reads system and process information from `/proc`.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt;

/// Jiffies one CPU line of `/proc/stat` has spent: in total and idle.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CpuTimes {
    pub total: u64,
    pub idle: u64,
}

impl CpuTimes {
    /// Busy percentage between an earlier sample and this one.
    pub fn busy_since(&self, before: &CpuTimes) -> f32 {
        let total = self.total.saturating_sub(before.total);
        let idle = self.idle.saturating_sub(before.idle);
        if total == 0 {
            return 0.0;
        }
        (100.0 * (total - idle.min(total)) as f64 / total as f64) as f32
    }
}

/// The `cpu` line first (all CPUs), then `cpu0`, `cpu1`, ...
pub fn cpu_times() -> Vec<CpuTimes> {
    fs::read_to_string("/proc/stat")
        .map(|s| parse_cpu_times(&s))
        .unwrap_or_default()
}

pub fn parse_cpu_times(stat: &str) -> Vec<CpuTimes> {
    stat.lines()
        .take_while(|l| l.starts_with("cpu"))
        .map(|l| {
            // user nice system idle iowait irq softirq steal (guest time is already in user)
            let v: Vec<u64> = l
                .split_whitespace()
                .skip(1)
                .take(8)
                .map(|x| x.parse().unwrap_or(0))
                .collect();
            let get = |i: usize| v.get(i).copied().unwrap_or(0);
            CpuTimes {
                total: v.iter().sum(),
                idle: get(3) + get(4),
            }
        })
        .collect()
}

/// Sizes in bytes.
#[derive(Clone, Copy, Debug, Default)]
pub struct Memory {
    pub total: u64,
    pub available: u64,
    pub swap_total: u64,
    pub swap_free: u64,
}

impl Memory {
    pub fn used(&self) -> u64 {
        self.total.saturating_sub(self.available)
    }

    pub fn swap_used(&self) -> u64 {
        self.swap_total.saturating_sub(self.swap_free)
    }
}

pub fn memory() -> Memory {
    let s = fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let mut m = Memory::default();
    for line in s.lines() {
        let mut it = line.split_whitespace();
        let (Some(key), Some(kb)) = (it.next(), it.next().and_then(|v| v.parse::<u64>().ok()))
        else {
            continue;
        };
        let bytes = kb * 1024;
        match key {
            "MemTotal:" => m.total = bytes,
            "MemAvailable:" => m.available = bytes,
            "SwapTotal:" => m.swap_total = bytes,
            "SwapFree:" => m.swap_free = bytes,
            _ => {}
        }
    }
    m
}

pub fn load_average() -> [f32; 3] {
    let s = fs::read_to_string("/proc/loadavg").unwrap_or_default();
    let mut it = s.split_whitespace().map(|v| v.parse().unwrap_or(0.0));
    [
        it.next().unwrap_or(0.0),
        it.next().unwrap_or(0.0),
        it.next().unwrap_or(0.0),
    ]
}

/// Seconds since boot.
pub fn uptime() -> f64 {
    fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|s| s.split_whitespace().next()?.parse().ok())
        .unwrap_or(0.0)
}

pub fn hostname() -> String {
    read_trimmed("/proc/sys/kernel/hostname").unwrap_or_else(|| "localhost".into())
}

pub fn kernel() -> String {
    read_trimmed("/proc/sys/kernel/osrelease").unwrap_or_default()
}

pub fn cpu_model() -> String {
    fs::read_to_string("/proc/cpuinfo")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("model name"))
                .and_then(|l| l.split_once(':'))
                .map(|(_, v)| v.split_whitespace().collect::<Vec<_>>().join(" "))
        })
        .unwrap_or_else(|| "CPU".into())
}

fn read_trimmed(path: &str) -> Option<String> {
    fs::read_to_string(path).ok().map(|s| s.trim().to_string())
}

/// One process, as read from `/proc/<pid>/stat`.
#[derive(Clone, Debug, PartialEq)]
pub struct ProcStat {
    pub pid: i32,
    pub name: String,
    /// `R`, `S`, `D`, `Z`, `T`, `I`, ...
    pub state: char,
    pub uid: u32,
    pub threads: u32,
    /// User plus system CPU time, in clock ticks.
    pub ticks: u64,
    pub rss_bytes: u64,
    pub kernel_thread: bool,
}

/// Reads every process in `/proc`, reusing its buffers between calls.
#[derive(Default)]
pub struct Scanner {
    buf: String,
    path: String,
    /// Full names of processes whose short name was cut, by pid and short name.
    full_names: HashMap<(i32, String), String>,
}

impl Scanner {
    /// Every process readable right now. Processes that exit while being read are skipped.
    pub fn scan(&mut self, out: &mut Vec<ProcStat>) {
        use std::fmt::Write as _;
        use std::io::Read as _;
        out.clear();
        let page = page_size();
        let Ok(dir) = fs::read_dir("/proc") else {
            return;
        };
        let mut seen = Vec::new();
        for e in dir.flatten() {
            let Some(pid) = e.file_name().to_str().and_then(|n| n.parse::<i32>().ok()) else {
                continue;
            };
            self.path.clear();
            let _ = write!(self.path, "/proc/{pid}/stat");
            self.buf.clear();
            let Ok(mut f) = fs::File::open(&self.path) else {
                continue;
            };
            if f.read_to_string(&mut self.buf).is_err() {
                continue;
            }
            // The owner of the /proc/<pid> directory. Files inside it belong to
            // root when a process makes itself non-dumpable (Electron apps do).
            let Ok(uid) = e.metadata().map(|m| m.uid()) else {
                continue;
            };
            let Some(mut p) = parse_stat(pid, uid, &self.buf, page) else {
                continue;
            };
            if p.name.len() == COMM_LEN && !p.kernel_thread {
                // The kernel keeps only 15 bytes of the name; the command line has
                // all of it. Read it once per process, not every refresh.
                let key = (pid, p.name.clone());
                let full = self
                    .full_names
                    .entry(key)
                    .or_insert_with(|| full_name(pid, &p.name).unwrap_or_default());
                if !full.is_empty() {
                    p.name = full.clone();
                }
                seen.push(pid);
            }
            out.push(p);
        }
        self.full_names.retain(|(pid, _), _| seen.contains(pid));
    }
}

const PF_KTHREAD: u64 = 0x0020_0000;
/// Longest name `/proc/<pid>/stat` holds (TASK_COMM_LEN - 1).
const COMM_LEN: usize = 15;

/// The program name from the command line, if it starts with the short name.
fn full_name(pid: i32, short: &str) -> Option<String> {
    let cmdline = fs::read(format!("/proc/{pid}/cmdline")).ok()?;
    let argv0 = cmdline.split(|&b| b == 0).next()?;
    let argv0 = String::from_utf8_lossy(argv0);
    let base = argv0.rsplit('/').next()?.split_whitespace().next()?;
    base.starts_with(short).then(|| base.to_string())
}

pub fn parse_stat(pid: i32, uid: u32, stat: &str, page: u64) -> Option<ProcStat> {
    // The name is in parentheses and may itself hold spaces and ')'.
    let open = stat.find('(')?;
    let close = stat.rfind(')')?;
    let name = stat.get(open + 1..close)?.to_string();
    // Fields after the name, numbered from 3 (state) as in proc(5).
    let rest: Vec<&str> = stat.get(close + 1..)?.split_whitespace().collect();
    let field = |n: usize| rest.get(n - 3).copied();
    let num = |n: usize| field(n).and_then(|v| v.parse::<u64>().ok()).unwrap_or(0);
    Some(ProcStat {
        pid,
        name,
        state: field(3)?.chars().next()?,
        uid,
        threads: num(20) as u32,
        ticks: num(14) + num(15),
        rss_bytes: num(24) * page,
        kernel_thread: num(9) & PF_KTHREAD != 0,
    })
}

fn page_size() -> u64 {
    // SAFETY: sysconf has no preconditions.
    let size = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
    if size > 0 {
        size as u64
    } else {
        4096
    }
}

/// User names by uid, from `/etc/passwd`.
pub fn users() -> HashMap<u32, String> {
    fs::read_to_string("/etc/passwd")
        .unwrap_or_default()
        .lines()
        .filter_map(|l| {
            let mut f = l.split(':');
            let name = f.next()?;
            let uid = f.nth(1)?.parse().ok()?;
            Some((uid, name.to_string()))
        })
        .collect()
}

/// The uid this program runs as.
pub fn my_uid() -> u32 {
    // SAFETY: getuid cannot fail.
    unsafe { libc::getuid() }
}

/// Sends `SIGTERM` (or `SIGKILL` with `force`) to `pid`.
pub fn signal(pid: i32, force: bool) -> io::Result<()> {
    if pid <= 0 {
        return Err(io::Error::from(io::ErrorKind::InvalidInput));
    }
    let sig = if force { libc::SIGKILL } else { libc::SIGTERM };
    // SAFETY: kill only reads its arguments; pid > 0 targets one process.
    if unsafe { libc::kill(pid, sig) } == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_stat_with_awkward_names() {
        // pid (comm) state ppid pgrp session tty tpgid flags minflt cminflt majflt cmajflt utime stime ...
        let line = "4242 (Web Content (x)) S 1 1 1 0 -1 4194560 10 0 0 0 150 50 0 0 20 0 17 0 100 1000 300 18446744073709551615";
        let p = parse_stat(4242, 1000, line, 4096).unwrap();
        assert_eq!(p.name, "Web Content (x)");
        assert_eq!(p.state, 'S');
        assert_eq!(p.ticks, 200);
        assert_eq!(p.threads, 17);
        assert_eq!(p.rss_bytes, 300 * 4096);
        assert!(!p.kernel_thread);

        let kthread = "2 (kthreadd) S 0 0 0 0 -1 2129984 0 0 0 0 0 1 0 0 20 0 1 0 1 0 0 0";
        assert!(parse_stat(2, 0, kthread, 4096).unwrap().kernel_thread);
        assert_eq!(parse_stat(1, 0, "garbage", 4096), None);
    }

    #[test]
    fn cpu_busy_percent() {
        let a = parse_cpu_times("cpu 100 0 100 700 100 0 0 0 0 0\ncpu0 1 2 3 4\nintr 5\n");
        assert_eq!(a.len(), 2);
        assert_eq!(
            a[0],
            CpuTimes {
                total: 1000,
                idle: 800
            }
        );
        let b = CpuTimes {
            total: 2000,
            idle: 1300,
        };
        assert_eq!(b.busy_since(&a[0]), 50.0);
        assert_eq!(a[0].busy_since(&a[0]), 0.0);
    }
}
