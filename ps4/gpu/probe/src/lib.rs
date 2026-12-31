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
    /// The self-test's `skip` list (its own cfg file says the rest).
    pub selftest_skip: Vec<String>,
    /// The present mode asked for: fifo, mailbox or immediate.
    pub present: String,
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
            selftest_skip: Vec::new(),
            present: "fifo".into(),
            then: String::new(),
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
    let mut failed = 0;
    for part in &cfg.parts {
        say(&format!("INFO part {part} starts"));
        let ok = match part.as_str() {
            "selftest" => {
                let r = selftest(&cfg);
                // the self-test put its own panic hook in
                say::install_hook();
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
