//! What the console is, its clocks, randomness, the allocator, the environment, the
//! standard streams, processes and panics.

use crate::{Config, Fail, Info, Outcome, Pass, emit};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

type R = Vec<(String, Outcome)>;

fn verdict(ok: bool, s: String) -> Outcome {
    if ok { Pass(s) } else { Fail(s) }
}

#[cfg(target_os = "freebsd")]
fn sysctl_str(name: &str, int: bool) -> String {
    let c = std::ffi::CString::new(name).unwrap();
    let mut buf = [0u8; 256];
    let mut len = buf.len();
    let rc = unsafe {
        libc::sysctlbyname(
            c.as_ptr(),
            buf.as_mut_ptr().cast(),
            &mut len,
            std::ptr::null(),
            0,
        )
    };
    if rc != 0 {
        return format!(
            "(errno {})",
            std::io::Error::last_os_error().raw_os_error().unwrap_or(-1)
        );
    }
    let b = &buf[..len.min(buf.len())];
    if int && len == 4 {
        return i32::from_le_bytes(b.try_into().unwrap()).to_string();
    }
    String::from_utf8_lossy(b)
        .trim_end_matches('\0')
        .trim()
        .replace('\n', " ")
}

pub fn info(_: &Config) -> R {
    let mut r = Vec::new();
    r.push((
        "target".into(),
        Info(format!(
            "os {}, family {}, arch {}, sony vendor {}, pointer {} bits",
            std::env::consts::OS,
            std::env::consts::FAMILY,
            std::env::consts::ARCH,
            cfg!(target_vendor = "sony"),
            usize::BITS
        )),
    ));
    r.push(("pid".into(), Info(format!("{}", std::process::id()))));
    r.push((
        "parallelism".into(),
        match std::thread::available_parallelism() {
            Ok(n) => Info(format!("{n}")),
            Err(e) => Info(format!("unknown: {e}")),
        },
    ));
    r.push((
        "args".into(),
        Info(format!("{:?}", std::env::args_os().collect::<Vec<_>>())),
    ));
    r.push((
        "current_exe".into(),
        Info(format!("{:?}", std::env::current_exe())),
    ));
    r.push((
        "current_dir".into(),
        Info(format!("{:?}", std::env::current_dir())),
    ));
    #[cfg(target_os = "freebsd")]
    for (name, int) in [
        ("kern.ostype", false),
        ("kern.osrelease", false),
        ("kern.version", false),
        ("hw.model", false),
        ("hw.ncpu", true),
        ("kern.smp.cpus", true),
        ("hw.pagesize", true),
    ] {
        r.push((format!("sysctl.{name}"), Info(sysctl_str(name, int))));
    }
    r
}

pub fn time(_: &Config) -> R {
    let mut r = Vec::new();
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    r.push((
        "system_time".into(),
        match now {
            Ok(d) => verdict(
                d.as_secs() > 1_704_067_200 && d.as_secs() < 4_102_444_800,
                format!("{} s after 1970 (2024 to 2100 expected)", d.as_secs()),
            ),
            Err(e) => Fail(format!("before 1970: {e:?}")),
        },
    ));
    let t0 = Instant::now();
    let mut ts0 = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut ts0) };
    std::thread::sleep(Duration::from_millis(100));
    let el = t0.elapsed();
    let mut ts1 = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut ts1) };
    let raw_ms =
        (ts1.tv_sec - ts0.tv_sec) as i64 * 1000 + (ts1.tv_nsec - ts0.tv_nsec) as i64 / 1_000_000;
    r.push((
        "sleep_100ms".into(),
        verdict(
            el >= Duration::from_millis(100)
                && el < Duration::from_millis(400)
                && (raw_ms - el.as_millis() as i64).abs() < 20,
            format!("Instant says {:?}, CLOCK_MONOTONIC says {raw_ms} ms", el),
        ),
    ));
    let t = Instant::now();
    std::thread::sleep(Duration::ZERO);
    r.push((
        "sleep_zero".into(),
        verdict(
            t.elapsed() < Duration::from_millis(50),
            format!("{:?}", t.elapsed()),
        ),
    ));
    let mut prev = Instant::now();
    let mut back = 0;
    for _ in 0..100_000 {
        let n = Instant::now();
        if n < prev {
            back += 1;
        }
        prev = n;
    }
    r.push((
        "monotonic".into(),
        verdict(back == 0, format!("100000 readings, {back} went back")),
    ));
    let mut res = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    let rc = unsafe { libc::clock_getres(libc::CLOCK_MONOTONIC, &mut res) };
    r.push((
        "resolution".into(),
        Info(format!(
            "clock_getres(CLOCK_MONOTONIC) {rc}: {} s {} ns",
            res.tv_sec, res.tv_nsec
        )),
    ));
    let mut tv = libc::timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    unsafe { libc::gettimeofday(&mut tv, std::ptr::null_mut()) };
    let st = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;
    r.push((
        "gettimeofday".into(),
        verdict(
            (tv.tv_sec as i64 - st).abs() <= 1,
            format!("{} against SystemTime {st}", tv.tv_sec),
        ),
    ));
    r
}

#[cfg(all(target_os = "freebsd", target_vendor = "sony"))]
unsafe extern "C" {
    fn gm_ps4_random_source() -> i32;
}

pub fn random(_: &Config) -> R {
    use std::hash::{BuildHasher, RandomState};
    let mut r = Vec::new();
    let (a, b) = (RandomState::new(), RandomState::new());
    let (ha, hb) = (a.hash_one(12345u64), b.hash_one(12345u64));
    r.push((
        "hash_seeds".into(),
        verdict(
            ha != hb,
            format!("two RandomStates hash 12345 to {ha:#x} and {hb:#x}"),
        ),
    ));
    let mut x = [0u8; 64];
    let mut y = [0u8; 64];
    let n1 = unsafe { libc::getrandom(x.as_mut_ptr().cast(), 64, 0) };
    let n2 = unsafe { libc::getrandom(y.as_mut_ptr().cast(), 64, 0) };
    r.push((
        "getrandom".into(),
        verdict(
            n1 == 64 && n2 == 64 && x != y && x.iter().any(|&v| v != 0),
            format!("{n1} and {n2} bytes, different: {}", x != y),
        ),
    ));
    #[cfg(all(target_os = "freebsd", target_vendor = "sony"))]
    {
        let src = unsafe { gm_ps4_random_source() };
        r.push((
            "source".into(),
            Info(match src {
                1 => "kern.arandom (sysctl)".into(),
                2 => "/dev/urandom".into(),
                3 => "libSceRandom (sceRandomGetRandomNumber)".into(),
                n => format!("none yet ({n})"),
            }),
        ));
    }
    #[cfg(target_os = "freebsd")]
    unsafe {
        let mib = [libc::CTL_KERN, libc::KERN_ARND];
        let mut buf = [0u8; 32];
        let mut len = buf.len();
        let rc = libc::sysctl(
            mib.as_ptr(),
            2,
            buf.as_mut_ptr().cast(),
            &mut len,
            std::ptr::null(),
            0,
        );
        r.push(("kern_arandom".into(), Info(format!("rc {rc}, {len} bytes"))));
        let fd = libc::open(c"/dev/urandom".as_ptr(), libc::O_RDONLY);
        let n = if fd >= 0 {
            libc::read(fd, buf.as_mut_ptr().cast(), 32)
        } else {
            -1
        };
        if fd >= 0 {
            libc::close(fd);
        }
        r.push(("dev_urandom".into(), Info(format!("open {fd}, read {n}"))));
    }
    r
}

pub fn hashmap(_: &Config) -> R {
    use std::collections::{BTreeMap, HashMap, HashSet};
    let mut m = HashMap::new();
    for i in 0..100_000u64 {
        m.insert(i, i * 3);
    }
    let ok = (0..100_000u64).all(|i| m.get(&i) == Some(&(i * 3)));
    let s: HashSet<String> = (0..1000).map(|i| format!("k{i}")).collect();
    let b: BTreeMap<u32, u32> = (0..1000).map(|i| (i, i)).collect();
    vec![(
        "insert_lookup".into(),
        verdict(
            ok && m.len() == 100_000 && s.len() == 1000 && b.len() == 1000,
            "100000 HashMap entries, 1000 HashSet strings, 1000 BTreeMap entries".into(),
        ),
    )]
}

pub fn alloc(_: &Config) -> R {
    let mut r = Vec::new();
    let mut small: Vec<Vec<u8>> = Vec::new();
    for i in 0..10_000 {
        small.push(vec![(i % 251) as u8; 16 + i % 512]);
    }
    let ok = small
        .iter()
        .enumerate()
        .all(|(i, v)| v.len() == 16 + i % 512 && v.iter().all(|&b| b == (i % 251) as u8));
    r.push((
        "small".into(),
        verdict(ok, "10000 blocks of 16 to 527 bytes".into()),
    ));
    drop(small);
    for mb in [64usize, 256, 1024] {
        let mut v: Vec<u8> = Vec::new();
        match v.try_reserve_exact(mb << 20) {
            Ok(()) => {
                v.resize(mb << 20, 1);
                let sum: u64 = v.iter().step_by(4096).map(|&b| b as u64).sum();
                r.push((
                    format!("big_{mb}mb"),
                    verdict(
                        sum == ((mb << 20) / 4096) as u64,
                        format!("{mb} MiB allocated and touched"),
                    ),
                ));
            }
            Err(e) => r.push((
                format!("big_{mb}mb"),
                if mb >= 1024 {
                    Info(format!("{mb} MiB refused: {e}"))
                } else {
                    Fail(format!("{mb} MiB refused: {e}"))
                },
            )),
        }
    }
    let layout = std::alloc::Layout::from_size_align(100_000, 65536).unwrap();
    let p = unsafe { std::alloc::alloc(layout) };
    r.push((
        "aligned_64k".into(),
        verdict(!p.is_null() && p as usize % 65536 == 0, format!("{p:?}")),
    ));
    if !p.is_null() {
        unsafe { std::alloc::dealloc(p, layout) };
    }
    r
}

pub fn process(_: &Config) -> R {
    let res = std::process::Command::new("/app0/eboot.bin").spawn();
    let o = match &res {
        Err(e) if cfg!(target_vendor = "sony") => verdict(
            e.kind() == std::io::ErrorKind::Unsupported,
            format!("spawn: {e} ({:?})", e.kind()),
        ),
        Err(e) => Info(format!("spawn: {e}")),
        Ok(_) => {
            if cfg!(target_vendor = "sony") {
                Fail("spawn returned a child".into())
            } else {
                Info("spawned".into())
            }
        }
    };
    vec![("spawn_fails".into(), o)]
}

pub fn env(_: &Config) -> R {
    let mut r = Vec::new();
    r.push((
        "vars".into(),
        Info(format!(
            "{} variables; HOME {:?}; home_dir {:?}; temp_dir {:?}",
            std::env::vars_os().count(),
            std::env::var_os("HOME"),
            std::env::home_dir(),
            std::env::temp_dir()
        )),
    ));
    unsafe { std::env::set_var("GM_SELFTEST_VAR", "value-1") };
    let got = std::env::var("GM_SELFTEST_VAR");
    unsafe { std::env::remove_var("GM_SELFTEST_VAR") };
    let gone = std::env::var("GM_SELFTEST_VAR").is_err();
    r.push((
        "set_get_remove".into(),
        verdict(
            got.as_deref() == Ok("value-1") && gone,
            format!("got {got:?}, removed {gone}"),
        ),
    ));
    r
}

pub fn stdio(_: &Config) -> R {
    let pid = std::process::id();
    println!("[gm-selftest] marker STDOUT-PRINTLN-{pid}");
    eprintln!("[gm-selftest] marker STDERR-EPRINTLN-{pid}");
    let l1 = format!("[gm-selftest] marker FD1-WRITE-{pid}\n");
    let l2 = format!("[gm-selftest] marker FD2-WRITE-{pid}\n");
    let w1 = unsafe { libc::write(1, l1.as_ptr().cast(), l1.len()) };
    let e1 = std::io::Error::last_os_error();
    let w2 = unsafe { libc::write(2, l2.as_ptr().cast(), l2.len()) };
    let e2 = std::io::Error::last_os_error();
    let tty = unsafe { (libc::isatty(1), libc::isatty(2)) };
    // Is sceKernelDebugOutText's text a format? The log shows what came of these two lines.
    #[cfg(all(target_os = "freebsd", target_vendor = "sony"))]
    unsafe {
        unsafe extern "C" {
            fn sceKernelDebugOutText(channel: i32, text: *const std::ffi::c_char, ...) -> i32;
        }
        sceKernelDebugOutText(
            0,
            c"[gm-selftest] marker KLOG-PERCENT 100%% and %d\n".as_ptr(),
            42i32,
        );
        sceKernelDebugOutText(
            0,
            c"[gm-selftest] marker KLOG-PLAIN no format here\n".as_ptr(),
        );
    }
    vec![
        ("println".into(), Pass("println! and eprintln! returned (markers STDOUT-PRINTLN, STDERR-EPRINTLN in the log, if fd 1 and 2 reach it)".into())),
        ("fds".into(), Info(format!("write(1) = {w1} ({e1}), write(2) = {w2} ({e2}), isatty {tty:?}"))),
    ]
}

// --- panics ---------------------------------------------------------------------------------

static EXPECT_THREAD_PANIC: AtomicBool = AtomicBool::new(false);
static THREAD_PANIC: Mutex<Option<String>> = Mutex::new(None);

pub fn install_hook() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let t = std::thread::current();
        let name = t.name().unwrap_or("<unnamed>").to_string();
        let msg = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "<no message>".into());
        let at = info
            .location()
            .map_or("?".into(), |l| format!("{}:{}", l.file(), l.line()));
        let line = format!("thread '{name}' panicked at {at}: {msg}");
        if EXPECT_THREAD_PANIC.load(Ordering::SeqCst) && name == "panicker" {
            *THREAD_PANIC.lock().unwrap() = Some(line);
            // panic=abort would end the process when the hook returns: this thread stays
            // here instead, so that the test goes on.
            loop {
                let ts = libc::timespec {
                    tv_sec: 3600,
                    tv_nsec: 0,
                };
                unsafe { libc::nanosleep(&ts, std::ptr::null_mut()) };
            }
        }
        emit(&format!("PANIC {line} (the process aborts now)"));
        let _ = std::fs::write("/data/gm-port/selftest-panic.txt", format!("{line}\n"));
        default(info);
    }));
}

pub fn panic_thread(_: &Config) -> R {
    EXPECT_THREAD_PANIC.store(true, Ordering::SeqCst);
    let h = std::thread::Builder::new()
        .name("panicker".into())
        .spawn(|| {
            let v: Vec<u32> = Vec::new();
            let i = v.len() + 3;
            let _ = v[i]; // index out of bounds, on purpose
        });
    if let Err(e) = h {
        return vec![("hook".into(), Fail(format!("spawn: {e}")))];
    }
    let until = Instant::now() + Duration::from_secs(5);
    while Instant::now() < until {
        if let Some(line) = THREAD_PANIC.lock().unwrap().clone() {
            EXPECT_THREAD_PANIC.store(false, Ordering::SeqCst);
            let ok = line.contains("panicker") && line.contains("index out of bounds");
            return vec![("hook".into(), verdict(ok, format!("the hook saw: {line}")))];
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    EXPECT_THREAD_PANIC.store(false, Ordering::SeqCst);
    vec![(
        "hook".into(),
        Fail("the hook did not run within 5 s".into()),
    )]
}

pub fn final_panic(cfg: &Config) {
    match cfg.final_panic.as_str() {
        "none" => emit("INFO final_panic: none (selftest.cfg)"),
        "thread" => {
            emit(
                "PASS final_panic: a deliberate panic in a thread comes next; the PANIC line after this one is it",
            );
            let _ = std::thread::Builder::new()
                .name("final-panicker".into())
                .spawn(|| panic!("deliberate panic in a thread, the self-test's last case"))
                .map(|h| h.join());
            std::thread::sleep(Duration::from_secs(5));
            emit("FAIL final_panic: the thread's panic did not end the process");
        }
        _ => {
            emit(
                "PASS final_panic: a deliberate panic on the main thread comes next; the PANIC line after this one is it",
            );
            panic!("deliberate panic on the main thread, the self-test's last case");
        }
    }
}
