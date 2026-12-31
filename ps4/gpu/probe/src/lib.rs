//! Stage 2's probe for the PS4 (ps4/gpu/README.md): one program, linked by ps4-kit's CMake, that
//! answers as many questions as one start on the console can.
//!
//! - `selftest`: stage 1's self-test cases (`gm_ps4_selftest::run`) through the kit's runtime,
//!   its allocator and its wraps: step A.
//! - `triangle`: wgpu 30's Vulkan backend on the kit's RADV, a triangle on the TV through the
//!   kit's swapchain on VideoOut, and one of its frames saved: step B.
//!
//! Everything is read from and written to `/data/gm-port/gpu/` (absolute paths: relative ones do
//! not work on the console, stage 1's run 1). `probe.cfg` there says which parts run, so a second
//! start can run others without a new eboot; `probe.txt` gets one line per step, written as it
//! happens; each line also goes to the kernel log as `[gm-gpu] ...`.
#![allow(clippy::missing_safety_doc)]

pub mod say;
pub mod triangle;

use std::fs;

pub use say::say;

/// The folder of everything this program reads and writes on the console.
pub const DIR: &str = "/data/gm-port/gpu";

/// `probe.cfg`: `key = value` lines, `#` comments.
#[derive(Clone, Debug)]
pub struct Cfg {
    /// Which parts run, in this order.
    pub parts: Vec<String>,
    /// How long the triangle stays on the TV.
    pub triangle_seconds: f32,
    /// Which presented frame of the triangle is saved (`triangle.ppm`).
    pub triangle_save_frame: u32,
    /// The self-test's `skip` list (its own cfg file says the rest); default `panic_thread`.
    pub selftest_skip: Vec<String>,
    /// The present mode asked for: fifo, mailbox or immediate.
    pub present: String,
    /// After this many seconds the probe gives up (a hang): a line, every thread's stack in
    /// `hang.txt`, then `then` is started anyway, or the program ends. 0: no time limit.
    pub probe_timeout: f32,
    /// A program started when the probe is done (`sceSystemServiceLoadExec`, as the loader starts
    /// one), with no arguments: a Rust executable then reads its own `args.txt`. Empty: none.
    pub then: String,
}

impl Default for Cfg {
    fn default() -> Cfg {
        Cfg {
            parts: vec!["selftest".into(), "triangle".into()],
            triangle_seconds: 12.0,
            triangle_save_frame: 30,
            selftest_skip: vec!["panic_thread".into()],
            present: "fifo".into(),
            then: String::new(),
            probe_timeout: 150.0,
        }
    }
}

impl Cfg {
    pub fn read(path: &str) -> (Cfg, Option<String>) {
        let mut cfg = Cfg::default();
        let Ok(text) = fs::read_to_string(path) else {
            return (cfg, None);
        };
        let list = |v: &str| -> Vec<String> {
            v.split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        };
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let (k, v) = (k.trim(), v.trim());
            match k {
                "parts" => cfg.parts = list(v),
                "triangle_seconds" => {
                    cfg.triangle_seconds = v.parse().unwrap_or(cfg.triangle_seconds)
                }
                "triangle_save_frame" => {
                    cfg.triangle_save_frame = v.parse().unwrap_or(cfg.triangle_save_frame)
                }
                "selftest_skip" => cfg.selftest_skip = list(v),
                "present" => cfg.present = v.into(),
                "then" => cfg.then = v.into(),
                "probe_timeout" => cfg.probe_timeout = v.parse().unwrap_or(cfg.probe_timeout),
                _ => say(&format!("INFO cfg: unknown key {k}")),
            }
        }
        (cfg, Some(text.lines().collect::<Vec<_>>().join("; ")))
    }
}

/// Stage 1's self-test, with every file of it under this program's folder (stage 1's own
/// `/data/gm-port/selftest*` files are left alone) and no deliberate panic at the end.
fn selftest(cfg: &Cfg) -> i32 {
    let mut st = gm_ps4_selftest::Config::ps4();
    st.results = format!("{DIR}/selftest.txt");
    st.cfg_file = format!("{DIR}/selftest.cfg");
    st.scratch_dir = format!("{DIR}/selftest-tmp");
    st.final_panic = "none".into();
    // panic_thread leaves its panicking thread parked inside the panic hook, which holds std's
    // hook lock for good (trip 1, start 3: the probe's next set_hook waited forever): stage 1
    // runs that case in its own self-test; here it is skipped unless selftest_skip says otherwise.
    st.skip.extend(cfg.selftest_skip.iter().cloned());
    gm_ps4_selftest::run(st)
}

/// The PS4's entry: called from c/main.c after the kit's runtime has started.
#[unsafe(no_mangle)]
pub extern "C" fn gm_gpu_probe_main() -> i32 {
    say::open(&format!("{DIR}/probe.txt"));
    let (cfg, text) = Cfg::read(&format!("{DIR}/probe.cfg"));
    say(&format!(
        "INFO start: gm-ps4-gpu-probe {} built {}, cfg {}",
        env!("CARGO_PKG_VERSION"),
        option_env!("GM_GPU_BUILD").unwrap_or("?"),
        text.unwrap_or_else(|| "absent, defaults".into())
    ));
    say::install_hook();
    say::install_logger();
    watchdog(&cfg);
    let mut failed = 0;
    for part in &cfg.parts {
        *PART.lock().unwrap() = part.clone();
        say(&format!("INFO part {part} starts"));
        let ok = match part.as_str() {
            "selftest" => {
                let r = selftest(&cfg);
                // The self-test put its own panic hook in: ours again, unless a panicking thread
                // parked in a hook holds the lock (then the probe goes on with the self-test's).
                say::install_hook_within(std::time::Duration::from_secs(2));
                say(&format!(
                    "INFO selftest returned {r} (results in {DIR}/selftest.txt)"
                ));
                r == 0
            }
            "triangle" => match triangle::run(&cfg) {
                Ok(()) => true,
                Err(e) => {
                    say(&format!("FAIL triangle: {e}"));
                    false
                }
            },
            other => {
                say(&format!("FAIL part {other}: no such part"));
                false
            }
        };
        if !ok {
            failed += 1;
        }
        say(&format!("INFO part {part} ends"));
    }
    say(&format!("INFO end: {failed} part(s) failed"));
    if !cfg.then.is_empty() {
        then(&cfg.then);
    }
    i32::from(failed != 0)
}

/// The part running now, for the watchdog's line.
static PART: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

/// The probe's time limit (`probe_timeout`): a thread that, when the probe has not ended by then,
/// says so, has the kit write every thread's stack to `hang.txt` (which wait it hangs in), and
/// starts `then` anyway (so a hang in one part does not cost the next program) or ends the program
/// through the kit's exit (the app closes; no hand at the console needed).
fn watchdog(cfg: &Cfg) {
    if cfg.probe_timeout <= 0.0 {
        return;
    }
    let limit = std::time::Duration::from_secs_f32(cfg.probe_timeout);
    let then_path = cfg.then.clone();
    let started = std::thread::Builder::new()
        .name("watchdog".into())
        .spawn(move || {
            std::thread::sleep(limit);
            let part = PART.lock().map(|p| p.clone()).unwrap_or_default();
            say(&format!(
                "FAIL watchdog: the probe has not ended after {} s (part {part}): every thread's stack in {DIR}/hang.txt",
                limit.as_secs()
            ));
            dump_stacks("gm-gpu-probe watchdog");
            if !then_path.is_empty() {
                then(&then_path);
            }
            say("INFO watchdog: ending the program");
            std::process::exit(124);
        });
    match started {
        Ok(_) => say(&format!("INFO watchdog: {} s", limit.as_secs())),
        Err(e) => say(&format!("INFO watchdog: not started ({e})")),
    }
}

/// Every thread's instruction pointer and return addresses into `hang.txt` (the kit's thread
/// dump, ps4_kit_diag.h).
#[cfg(all(target_os = "freebsd", target_vendor = "sony"))]
fn dump_stacks(reason: &str) {
    unsafe extern "C" {
        fn ps4_dump_thread_stacks(path: *const std::ffi::c_char, reason: *const std::ffi::c_char);
    }
    let path = std::ffi::CString::new(format!("{DIR}/hang.txt")).unwrap_or_default();
    let reason = std::ffi::CString::new(reason).unwrap_or_default();
    unsafe { ps4_dump_thread_stacks(path.as_ptr(), reason.as_ptr()) };
}

#[cfg(not(all(target_os = "freebsd", target_vendor = "sony")))]
fn dump_stacks(_reason: &str) {}

/// Replaces this program with `path` (the loader's way: the same process, title and sandbox).
/// Returns only when the system refuses.
#[cfg(all(target_os = "freebsd", target_vendor = "sony"))]
fn then(path: &str) {
    unsafe extern "C" {
        fn sceSystemServiceLoadExec(
            path: *const std::ffi::c_char,
            argv: *const *const std::ffi::c_char,
        ) -> i32;
    }
    match fs::metadata(path) {
        Ok(m) => say(&format!(
            "INFO then: {path} ({} bytes), starting it",
            m.len()
        )),
        Err(e) => {
            say(&format!("FAIL then: {path}: {e}"));
            return;
        }
    }
    let c = std::ffi::CString::new(path).unwrap_or_default();
    let argv: [*const std::ffi::c_char; 1] = [std::ptr::null()];
    let r = unsafe { sceSystemServiceLoadExec(c.as_ptr(), argv.as_ptr()) };
    say(&format!(
        "FAIL then: sceSystemServiceLoadExec returned {r:#x}"
    ));
}

#[cfg(not(all(target_os = "freebsd", target_vendor = "sony")))]
fn then(path: &str) {
    say(&format!(
        "INFO then: {path} would be started on the console"
    ));
}
