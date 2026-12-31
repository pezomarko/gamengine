//! The probe's lines: to its results file (one unbuffered write a line, so a crash keeps every
//! line before it) and to the kernel log as `[gm-gpu] ...` (stderr on the PC).

use std::fs::File;
use std::io::Write;
use std::sync::Mutex;
use std::time::Instant;

static OUT: Mutex<Option<File>> = Mutex::new(None);
static START: Mutex<Option<Instant>> = Mutex::new(None);

#[cfg(all(target_os = "freebsd", target_vendor = "sony"))]
unsafe extern "C" {
    fn sceKernelDebugOutText(channel: i32, text: *const std::ffi::c_char, ...) -> i32;
}

/// To the console's log, or stderr elsewhere.
pub fn klog(line: &str) {
    #[cfg(all(target_os = "freebsd", target_vendor = "sony"))]
    {
        // The text may be read as a format: no '%' reaches it.
        let mut s: Vec<u8> = format!("[gm-gpu] {line}\n").replace('%', "#").into_bytes();
        s.push(0);
        unsafe { sceKernelDebugOutText(0, s.as_ptr().cast()) };
    }
    #[cfg(not(all(target_os = "freebsd", target_vendor = "sony")))]
    eprintln!("[gm-gpu] {line}");
}

/// Opens (truncates) the results file; until then lines go to the log only.
pub fn open(path: &str) {
    if let Some(dir) = std::path::Path::new(path).parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    *START.lock().unwrap() = Some(Instant::now());
    match File::create(path) {
        Ok(f) => *OUT.lock().unwrap() = Some(f),
        Err(e) => klog(&format!("FAIL open {path}: {e}; lines go to the log only")),
    }
}

/// One line, with the seconds since `open`.
pub fn say(line: &str) {
    let t = START
        .lock()
        .ok()
        .and_then(|s| s.map(|s| s.elapsed().as_secs_f64()))
        .unwrap_or(0.0);
    let line = format!("{t:8.3} {line}");
    klog(&line);
    if let Ok(mut g) = OUT.lock()
        && let Some(f) = g.as_mut()
    {
        let _ = f.write_all(format!("{line}\n").as_bytes());
    }
}

/// A panic is a line of its own before the process aborts (panic = abort).
pub fn install_hook() {
    std::panic::set_hook(Box::new(|info| {
        let at = info
            .location()
            .map(|l| format!("{}:{}", l.file(), l.line()))
            .unwrap_or_default();
        let msg = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "?".into());
        let thread = std::thread::current();
        say(&format!(
            "PANIC in thread {}: {msg} at {at} (the process aborts now)",
            thread.name().unwrap_or("?")
        ));
    }));
}

/// `install_hook` on a thread of its own, waited for at most `limit`: std's hook lock is held for
/// as long as a hook runs, and a thread parked inside a hook holds it for good.
pub fn install_hook_within(limit: std::time::Duration) {
    let (tx, rx) = std::sync::mpsc::channel();
    let spawned = std::thread::Builder::new()
        .name("set-hook".into())
        .spawn(move || {
            install_hook();
            let _ = tx.send(());
        });
    match spawned {
        Ok(_) if rx.recv_timeout(limit).is_ok() => {}
        Ok(_) => say("INFO panic hook: not replaced (a panicking thread holds std's hook lock)"),
        Err(e) => say(&format!("INFO panic hook: not replaced ({e})")),
    }
}

struct Logger;

impl log::Log for Logger {
    fn enabled(&self, m: &log::Metadata) -> bool {
        m.level() <= log::Level::Warn
            || (m.level() <= log::Level::Info && !m.target().starts_with("wgpu"))
    }

    fn log(&self, r: &log::Record) {
        if self.enabled(r.metadata()) {
            say(&format!("LOG {} {}: {}", r.level(), r.target(), r.args()));
        }
    }

    fn flush(&self) {}
}

static LOGGER: Logger = Logger;

/// wgpu's warnings and errors (and every crate's info but wgpu's) become lines too.
pub fn install_logger() {
    if log::set_logger(&LOGGER).is_ok() {
        log::set_max_level(log::LevelFilter::Info);
    }
}
