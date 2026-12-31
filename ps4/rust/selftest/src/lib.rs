//! The self-test of Rust's standard library on the PS4 (gate 1a, ps4/rust/README.md).
//!
//! One line per case, `PASS name: what it saw`, `FAIL name: ...`, `INFO name: ...` (a fact,
//! no verdict) or `SKIP name: why`, written to the results file and to the console's log with
//! the prefix `[gm-selftest]`, each line out before the next case starts, so a crash leaves
//! every line before it. Cases run in order, from the plainest to the riskiest; a watchdog
//! that needs nothing but the kernel's clock gives up on a case that hangs, says so, and goes
//! on with the next one in a new thread.
//!
//! Settings come from a file the console's FTP server can change between two starts
//! (`/data/gm-port/selftest.cfg` on the PS4), `key = value` lines:
//!   server = 192.168.1.20      the PC that runs ps4/rust/selftest/pc-server.py
//!   tcp_port = 47101           its TCP echo port; udp_port = 47102 its UDP echo port
//!   skip = name,name           cases not to run; only = name,name runs just these
//!   final_panic = main         main (default), thread or none: the last case
//!   case_timeout = 30          seconds before the watchdog gives up on a case

use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::sync::Mutex;
use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};

mod abi;
mod basics;
mod fsnet;
mod probe;
mod sync;

/// Where the results go and what the cases talk to.
pub struct Config {
    pub results: String,
    pub cfg_file: String,
    pub scratch_dir: String,
    pub server: String,
    pub tcp_port: u16,
    pub udp_port: u16,
    pub skip: Vec<String>,
    pub only: Vec<String>,
    pub final_panic: String,
    pub case_timeout: i64,
}

impl Config {
    pub fn ps4() -> Config {
        Config {
            results: "/data/gm-port/selftest.txt".into(),
            cfg_file: "/data/gm-port/selftest.cfg".into(),
            scratch_dir: "/data/gm-port/selftest-tmp".into(),
            server: "192.168.1.20".into(),
            tcp_port: 47101,
            udp_port: 47102,
            skip: Vec::new(),
            only: Vec::new(),
            final_panic: "main".into(),
            case_timeout: 30,
        }
    }

    fn read_file(&mut self) -> Option<String> {
        let text = fs::read_to_string(&self.cfg_file).ok()?;
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let (k, v) = (k.trim(), v.trim());
            let list = || {
                v.split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            };
            match k {
                "server" => self.server = v.into(),
                "tcp_port" => self.tcp_port = v.parse().unwrap_or(self.tcp_port),
                "udp_port" => self.udp_port = v.parse().unwrap_or(self.udp_port),
                "skip" => self.skip = list(),
                "only" => self.only = list(),
                "final_panic" => self.final_panic = v.into(),
                "case_timeout" => self.case_timeout = v.parse().unwrap_or(self.case_timeout),
                _ => {}
            }
        }
        Some(
            text.lines()
                .filter(|l| !l.trim().is_empty())
                .collect::<Vec<_>>()
                .join("; "),
        )
    }
}

/// A case's verdict.
pub enum Outcome {
    Pass(String),
    Fail(String),
    Info(String),
    Skip(String),
}
pub use Outcome::{Fail, Info, Pass, Skip};

type Case = (&'static str, fn(&Config) -> Vec<(String, Outcome)>);

static OUT: Mutex<Option<File>> = Mutex::new(None);
static LINES: AtomicUsize = AtomicUsize::new(0);

#[cfg(all(target_os = "freebsd", target_vendor = "sony"))]
unsafe extern "C" {
    fn sceKernelDebugOutText(channel: i32, text: *const std::ffi::c_char, ...) -> i32;
}

/// To the console's log (the kernel-log stream, TCP 3232 under GoldHEN), or stderr elsewhere.
pub fn klog(line: &str) {
    #[cfg(all(target_os = "freebsd", target_vendor = "sony"))]
    {
        // The text may be read as a format: no '%' reaches it.
        let mut s: Vec<u8> = format!("[gm-selftest] {line}\n")
            .replace('%', "#")
            .into_bytes();
        s.push(0);
        unsafe { sceKernelDebugOutText(0, s.as_ptr().cast()) };
    }
    #[cfg(not(all(target_os = "freebsd", target_vendor = "sony")))]
    eprintln!("[gm-selftest] {line}");
}

/// One result line, to the file (unbuffered: one write per line) and to the log.
pub fn emit(line: &str) {
    klog(line);
    if let Ok(mut g) = OUT.lock() {
        if let Some(f) = g.as_mut() {
            let _ = f.write_all(format!("{line}\n").as_bytes());
        }
    }
    LINES.fetch_add(1, Ordering::Relaxed);
}

fn report(case: &str, results: Vec<(String, Outcome)>) {
    for (name, o) in results {
        let full = if name.is_empty() {
            case.to_string()
        } else {
            format!("{case}.{name}")
        };
        let line = match o {
            Pass(s) => format!("PASS {full}: {s}"),
            Fail(s) => format!("FAIL {full}: {s}"),
            Info(s) => format!("INFO {full}: {s}"),
            Skip(s) => format!("SKIP {full}: {s}"),
        };
        emit(&line);
    }
}

fn cases() -> Vec<Case> {
    vec![
        ("info", basics::info),
        ("abi", abi::cases),
        ("umtx", sync::umtx),
        ("time", basics::time),
        ("threads", sync::threads),
        ("locks", sync::locks),
        ("channels", sync::channels),
        ("tls", sync::tls),
        ("random", basics::random),
        ("hashmap", basics::hashmap),
        ("alloc", basics::alloc),
        ("fs", fsnet::fs),
        ("net_local", fsnet::net_local),
        ("net_pc", fsnet::net_pc),
        ("net_probe", probe::cases),
        ("dns", fsnet::dns),
        ("process", basics::process),
        ("env", basics::env),
        ("stdio", basics::stdio),
        ("panic_thread", basics::panic_thread),
    ]
}

/// The kernel's monotonic clock in milliseconds, with no std in between (the watchdog's).
fn mono_ms() -> i64 {
    let mut ts = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut ts) };
    ts.tv_sec as i64 * 1000 + ts.tv_nsec as i64 / 1_000_000
}

static CASE_INDEX: AtomicUsize = AtomicUsize::new(0);
static CASE_START: AtomicI64 = AtomicI64::new(0);
static DONE: AtomicUsize = AtomicUsize::new(0);

fn run_from(cfg: &'static Config, first: usize) {
    let all = cases();
    for (i, (name, f)) in all.iter().enumerate().skip(first) {
        let skipped = cfg.skip.iter().any(|s| s == name)
            || (!cfg.only.is_empty() && !cfg.only.iter().any(|s| s == name));
        CASE_INDEX.store(i, Ordering::SeqCst);
        CASE_START.store(mono_ms(), Ordering::SeqCst);
        if skipped {
            report(
                name,
                vec![(String::new(), Skip("skipped by selftest.cfg".into()))],
            );
            continue;
        }
        klog(&format!("case {name} starts"));
        let results = f(cfg);
        if CASE_INDEX.load(Ordering::SeqCst) != i {
            return; // the watchdog gave up on this runner; another one has gone on
        }
        report(name, results);
    }
    CASE_INDEX.store(usize::MAX, Ordering::SeqCst);
    DONE.store(1, Ordering::SeqCst);
}

fn watchdog(cfg: &'static Config) {
    loop {
        let ts = libc::timespec {
            tv_sec: 0,
            tv_nsec: 200_000_000,
        };
        unsafe { libc::nanosleep(&ts, std::ptr::null_mut()) };
        if DONE.load(Ordering::SeqCst) != 0 {
            return;
        }
        let i = CASE_INDEX.load(Ordering::SeqCst);
        if i == usize::MAX {
            return;
        }
        let waited = mono_ms() - CASE_START.load(Ordering::SeqCst);
        if waited > cfg.case_timeout * 1000 {
            let name = cases()[i].0;
            // Taken from the hung runner before anything else, so its late lines are dropped.
            CASE_INDEX.store(usize::MAX - 1, Ordering::SeqCst);
            emit(&format!(
                "FAIL {name}: no answer after {waited} ms, given up (it may still be blocked)"
            ));
            let next = i + 1;
            CASE_START.store(mono_ms(), Ordering::SeqCst);
            if std::thread::Builder::new()
                .name(format!("runner{next}"))
                .spawn(move || run_from(cfg, next))
                .is_err()
            {
                emit("FAIL watchdog: cannot start a new runner thread; stopping");
                return;
            }
        }
    }
}

/// The whole test. Returns the process exit code, unless the final case panics (it does, on
/// purpose, with `final_panic = main`).
pub fn run(mut cfg: Config) -> i32 {
    let _ = fs::create_dir_all(std::path::Path::new(&cfg.results).parent().unwrap());
    match OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(&cfg.results)
    {
        Ok(f) => *OUT.lock().unwrap() = Some(f),
        Err(e) => klog(&format!(
            "FAIL open {}: {e}; results go to the log only",
            cfg.results
        )),
    }
    let cfg_text = cfg.read_file();
    emit(&format!(
        "INFO start: gm-ps4-selftest {} built {}, config {}",
        env!("CARGO_PKG_VERSION"),
        option_env!("GM_SELFTEST_BUILD").unwrap_or("?"),
        cfg_text.map_or_else(|| format!("{} absent, defaults", cfg.cfg_file), |t| t)
    ));
    basics::install_hook();
    let cfg: &'static Config = Box::leak(Box::new(cfg));
    let wd = std::thread::Builder::new()
        .name("watchdog".into())
        .spawn(move || watchdog(cfg));
    if let Err(e) = &wd {
        emit(&format!("FAIL watchdog: thread not started: {e}"));
    }
    // The cases run in a thread of their own, so that the main thread is free for the last one
    // even when a case hangs; it waits with the kernel's sleep, nothing of std's.
    let runner = std::thread::Builder::new()
        .name("runner0".into())
        .spawn(move || run_from(cfg, 0));
    if let Err(e) = runner {
        emit(&format!(
            "FAIL runner: thread not started ({e}); the cases run on the main thread"
        ));
        run_from(cfg, 0);
    }
    while DONE.load(Ordering::SeqCst) == 0 {
        let ts = libc::timespec {
            tv_sec: 0,
            tv_nsec: 100_000_000,
        };
        unsafe { libc::nanosleep(&ts, std::ptr::null_mut()) };
    }
    if let Ok(wd) = wd {
        let _ = wd.join();
    }
    emit(&format!(
        "INFO end: {} lines before this one",
        LINES.load(Ordering::Relaxed)
    ));
    basics::final_panic(cfg);
    0
}

/// The PS4's entry: called from c/main.c.
#[unsafe(no_mangle)]
pub extern "C" fn gm_selftest_main(_argc: i32, _argv: *const *const std::ffi::c_char) -> i32 {
    let mut cfg = Config::ps4();
    // Started by stage 0's loader from a folder of /data (not from its package's /app0): the
    // results go next to the eboot, so that a run through the loader and one from the package
    // do not overwrite each other.
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent().filter(|d| d.starts_with("/data")) {
            cfg.results = dir.join("selftest.txt").to_string_lossy().into_owned();
            cfg.scratch_dir = dir.join("selftest-tmp").to_string_lossy().into_owned();
        }
    }
    run(cfg)
}
