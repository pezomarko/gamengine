//! Threads, the kernel's wait primitive under std's locks, locks, channels and thread-locals.

#[cfg(not(target_os = "freebsd"))]
use crate::Skip;
use crate::{Config, Fail, Info, Outcome, Pass};
use std::cell::{Cell, RefCell};
#[cfg(target_os = "freebsd")]
use std::sync::atomic::AtomicU32;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Barrier, Condvar, Mutex, OnceLock, RwLock, mpsc};
use std::thread;
use std::time::{Duration, Instant};

type R = Vec<(String, Outcome)>;

fn verdict(ok: bool, s: String) -> Outcome {
    if ok { Pass(s) } else { Fail(s) }
}

/// The two ways of giving `_umtx_op(UMTX_OP_WAIT_UINT_PRIVATE)` a timeout, measured: a relative
/// timespec (FreeBSD 9 and later; patches/std/0001) and std's own absolute `_umtx_time`
/// (FreeBSD 10 and later). A waker thread ends a wait after 1.5 s, so a kernel that reads the
/// second form as days still answers.
#[cfg(target_os = "freebsd")]
pub fn umtx(_: &Config) -> R {
    use std::ptr::null_mut;
    let mut r = Vec::new();
    let word = Arc::new(AtomicU32::new(0));
    let wait = |ts: *mut libc::c_void, size: usize| unsafe {
        libc::_umtx_op(
            word.as_ptr().cast(),
            libc::UMTX_OP_WAIT_UINT_PRIVATE,
            0,
            size as *mut libc::c_void,
            ts,
        )
    };
    let errno = || std::io::Error::last_os_error().raw_os_error().unwrap_or(-1);

    // A value that differs: no wait at all.
    word.store(1, Ordering::SeqCst);
    let t = Instant::now();
    let rc = wait(null_mut(), 0);
    r.push((
        "mismatch".into(),
        verdict(
            rc == 0 && t.elapsed() < Duration::from_millis(50),
            format!("rc {rc}, {:?}", t.elapsed()),
        ),
    ));
    word.store(0, Ordering::SeqCst);

    let waker = |after: Duration| {
        let w = word.clone();
        thread::spawn(move || {
            thread::sleep(after);
            w.store(2, Ordering::SeqCst);
            unsafe {
                libc::_umtx_op(
                    w.as_ptr().cast(),
                    libc::UMTX_OP_WAKE_PRIVATE,
                    i32::MAX as libc::c_ulong,
                    null_mut(),
                    null_mut(),
                )
            };
        })
    };

    let mut rel = libc::timespec {
        tv_sec: 0,
        tv_nsec: 50_000_000,
    };
    let h = waker(Duration::from_millis(1500));
    let t = Instant::now();
    let rc = wait((&mut rel as *mut libc::timespec).cast(), 0);
    let (el, e) = (t.elapsed(), errno());
    r.push((
        "relative_50ms".into(),
        verdict(
            rc == -1
                && e == libc::ETIMEDOUT
                && el >= Duration::from_millis(45)
                && el < Duration::from_millis(500),
            format!("rc {rc}, errno {e}, waited {el:?}"),
        ),
    ));
    let _ = h.join();
    word.store(0, Ordering::SeqCst);

    let mut now = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut now) };
    let mut abs = libc::_umtx_time {
        _timeout: libc::timespec {
            tv_sec: now.tv_sec + (now.tv_nsec + 50_000_000) / 1_000_000_000,
            tv_nsec: (now.tv_nsec + 50_000_000) % 1_000_000_000,
        },
        _flags: libc::UMTX_ABSTIME,
        _clockid: libc::CLOCK_MONOTONIC as u32,
    };
    let h = waker(Duration::from_millis(1500));
    let t = Instant::now();
    let rc = wait(
        (&mut abs as *mut libc::_umtx_time).cast(),
        size_of::<libc::_umtx_time>(),
    );
    let (el, e) = (t.elapsed(), errno());
    let what = if el < Duration::from_millis(500) && e == libc::ETIMEDOUT {
        "the kernel knows _umtx_time (absolute deadline kept)"
    } else if el >= Duration::from_millis(1400) {
        "the kernel took the deadline as a duration: the waker ended it (no _umtx_time; patch 0001 needed)"
    } else {
        "neither"
    };
    r.push((
        "std_abstime_50ms".into(),
        Info(format!("rc {rc}, errno {e}, waited {el:?}: {what}")),
    ));
    let _ = h.join();
    word.store(0, Ordering::SeqCst);

    let h = waker(Duration::from_millis(100));
    let t = Instant::now();
    let rc = wait(null_mut(), 0);
    let el = t.elapsed();
    r.push((
        "wake".into(),
        verdict(
            rc == 0
                && el >= Duration::from_millis(90)
                && el < Duration::from_millis(1000)
                && word.load(Ordering::SeqCst) == 2,
            format!("rc {rc}, woken after {el:?}"),
        ),
    ));
    let _ = h.join();
    r
}

#[cfg(not(target_os = "freebsd"))]
pub fn umtx(_: &Config) -> R {
    vec![("".into(), Skip("_umtx_op is FreeBSD's".into()))]
}

pub fn threads(_: &Config) -> R {
    let mut r = Vec::new();
    let h = thread::Builder::new()
        .name("one".into())
        .spawn(|| (thread::current().name().map(String::from), 6 * 7));
    r.push((
        "spawn_join".into(),
        match h.map(|h| h.join()) {
            Ok(Ok((name, v))) => verdict(
                v == 42 && name.as_deref() == Some("one"),
                format!("value {v}, name {name:?}"),
            ),
            Ok(Err(_)) => Fail("the thread panicked".into()),
            Err(e) => Fail(format!("spawn: {e}")),
        },
    ));
    let n = 64;
    let count = Arc::new(AtomicUsize::new(0));
    let t = Instant::now();
    let hs: Vec<_> = (0..n)
        .map(|i| {
            let c = count.clone();
            thread::Builder::new()
                .name(format!("many{i}"))
                .spawn(move || {
                    let mut x = i as u64;
                    for k in 0..100_000u64 {
                        x = x.wrapping_mul(6364136223846793005).wrapping_add(k);
                    }
                    c.fetch_add(1, Ordering::SeqCst);
                    x
                })
        })
        .collect();
    let started = hs.iter().filter(|h| h.is_ok()).count();
    let joined = hs
        .into_iter()
        .filter_map(|h| h.ok())
        .map(|h| h.join().is_ok())
        .filter(|&ok| ok)
        .count();
    r.push((
        "many_64".into(),
        verdict(
            started == n && joined == n && count.load(Ordering::SeqCst) == n,
            format!("{started} started, {joined} joined, in {:?}", t.elapsed()),
        ),
    ));
    let s = thread::scope(|s| {
        let a = s.spawn(|| 1);
        let b = s.spawn(|| 2);
        a.join().unwrap_or(0) + b.join().unwrap_or(0)
    });
    r.push(("scoped".into(), verdict(s == 3, format!("sum {s}"))));
    fn depth(n: u32) -> u32 {
        let buf = std::hint::black_box([n as u8; 1024]);
        if n == 0 {
            0
        } else {
            depth(n - 1) + 1 + (buf[1023] as u32 & 0)
        }
    }
    let h = thread::Builder::new()
        .stack_size(8 << 20)
        .spawn(|| depth(4000));
    r.push((
        "stack_8mb".into(),
        match h.map(|h| h.join()) {
            Ok(Ok(v)) => verdict(v == 4000, "4000 frames of 1 KiB on an 8 MiB stack".into()),
            Ok(Err(_)) => Fail("panicked".into()),
            Err(e) => Fail(format!("spawn: {e}")),
        },
    ));
    let ids: Vec<_> = (0..4)
        .map(|_| thread::spawn(|| thread::current().id()))
        .filter_map(|h| h.join().ok())
        .collect();
    let distinct = ids.iter().collect::<std::collections::HashSet<_>>().len();
    r.push((
        "ids".into(),
        verdict(
            distinct == 4 && !ids.contains(&thread::current().id()),
            format!("{distinct} distinct ids"),
        ),
    ));
    let t = thread::current();
    r.push((
        "current".into(),
        Info(format!("this thread: name {:?}, id {:?}", t.name(), t.id())),
    ));
    r
}

pub fn locks(_: &Config) -> R {
    let mut r = Vec::new();
    let m = Arc::new(Mutex::new(0u64));
    let t = Instant::now();
    let hs: Vec<_> = (0..8)
        .map(|_| {
            let m = m.clone();
            thread::spawn(move || {
                for _ in 0..100_000 {
                    *m.lock().unwrap() += 1;
                }
            })
        })
        .collect();
    hs.into_iter().for_each(|h| drop(h.join()));
    let v = *m.lock().unwrap();
    r.push((
        "mutex_8x100k".into(),
        verdict(v == 800_000, format!("{v} in {:?}", t.elapsed())),
    ));

    // Condvar ping-pong between two threads.
    let pair = Arc::new((Mutex::new(0u32), Condvar::new()));
    let p2 = pair.clone();
    let t = Instant::now();
    let h = thread::spawn(move || {
        let (m, c) = &*p2;
        for i in 0..1000 {
            let mut g = m.lock().unwrap();
            while *g != i * 2 + 1 {
                g = c.wait(g).unwrap();
            }
            *g += 1;
            c.notify_all();
        }
    });
    {
        let (m, c) = &*pair;
        for i in 0..1000 {
            let mut g = m.lock().unwrap();
            while *g != i * 2 {
                g = c.wait(g).unwrap();
            }
            *g += 1;
            c.notify_all();
        }
    }
    let _ = h.join();
    r.push((
        "condvar_pingpong".into(),
        verdict(
            *pair.0.lock().unwrap() == 2000,
            format!("2000 hand-overs in {:?}", t.elapsed()),
        ),
    ));

    let (m, c) = (Mutex::new(()), Condvar::new());
    let t = Instant::now();
    let (_g, res) = c
        .wait_timeout(m.lock().unwrap(), Duration::from_millis(100))
        .unwrap();
    let el = t.elapsed();
    r.push((
        "condvar_timeout_100ms".into(),
        verdict(
            res.timed_out() && el >= Duration::from_millis(100) && el < Duration::from_millis(600),
            format!("timed out {}, after {el:?}", res.timed_out()),
        ),
    ));

    // A token left by an earlier unpark (scoped threads leave one) ends the first park at once.
    thread::park_timeout(Duration::ZERO);
    let t = Instant::now();
    thread::park_timeout(Duration::from_millis(100));
    let el = t.elapsed();
    r.push((
        "park_timeout_100ms".into(),
        verdict(
            el >= Duration::from_millis(90) && el < Duration::from_millis(600),
            format!("{el:?}"),
        ),
    ));

    let rw = Arc::new(RwLock::new(vec![0u32; 16]));
    let hs: Vec<_> = (0..8)
        .map(|i| {
            let rw = rw.clone();
            thread::spawn(move || {
                let mut bad = 0;
                for k in 0..20_000u32 {
                    if i % 4 == 0 {
                        let mut w = rw.write().unwrap();
                        w.iter_mut().for_each(|x| *x = k);
                    } else {
                        let g = rw.read().unwrap();
                        if g.iter().any(|&x| x != g[0]) {
                            bad += 1;
                        }
                    }
                }
                bad
            })
        })
        .collect();
    let bad: u32 = hs.into_iter().filter_map(|h| h.join().ok()).sum();
    r.push((
        "rwlock".into(),
        verdict(bad == 0, format!("2 writers, 6 readers, {bad} torn reads")),
    ));

    let once: Arc<OnceLock<u32>> = Arc::new(OnceLock::new());
    let calls = Arc::new(AtomicUsize::new(0));
    let hs: Vec<_> = (0..8)
        .map(|i| {
            let (o, c) = (once.clone(), calls.clone());
            thread::spawn(move || {
                *o.get_or_init(|| {
                    c.fetch_add(1, Ordering::SeqCst);
                    thread::sleep(Duration::from_millis(20));
                    i
                })
            })
        })
        .collect();
    let vals: Vec<u32> = hs.into_iter().filter_map(|h| h.join().ok()).collect();
    r.push((
        "once_lock".into(),
        verdict(
            calls.load(Ordering::SeqCst) == 1 && vals.windows(2).all(|w| w[0] == w[1]),
            format!(
                "{} init call(s), values {vals:?}",
                calls.load(Ordering::SeqCst)
            ),
        ),
    ));

    let b = Arc::new(Barrier::new(8));
    let hs: Vec<_> = (0..8)
        .map(|_| {
            let b = b.clone();
            thread::spawn(move || b.wait().is_leader())
        })
        .collect();
    let leaders = hs
        .into_iter()
        .filter_map(|h| h.join().ok())
        .filter(|&l| l)
        .count();
    r.push((
        "barrier".into(),
        verdict(leaders == 1, format!("{leaders} leader(s) of 8")),
    ));
    r
}

pub fn channels(_: &Config) -> R {
    let mut r = Vec::new();
    let (tx, rx) = mpsc::channel::<u64>();
    let hs: Vec<_> = (0..4)
        .map(|p| {
            let tx = tx.clone();
            thread::spawn(move || {
                (0..10_000u64).for_each(|i| {
                    let _ = tx.send(p * 1_000_000 + i);
                })
            })
        })
        .collect();
    drop(tx);
    let got: Vec<u64> = rx.iter().collect();
    hs.into_iter().for_each(|h| drop(h.join()));
    r.push((
        "mpsc_4x10k".into(),
        verdict(got.len() == 40_000, format!("{} messages", got.len())),
    ));

    let (tx, rx) = mpsc::sync_channel::<u32>(2);
    let h = thread::spawn(move || {
        (0..1000).for_each(|i| {
            let _ = tx.send(i);
        })
    });
    let sum: u32 = rx.iter().sum();
    let _ = h.join();
    r.push((
        "sync_channel".into(),
        verdict(sum == 499_500, format!("sum {sum}")),
    ));

    let (_tx, rx) = mpsc::channel::<u32>();
    let t = Instant::now();
    let res = rx.recv_timeout(Duration::from_millis(100));
    let el = t.elapsed();
    r.push((
        "recv_timeout_100ms".into(),
        verdict(
            res == Err(mpsc::RecvTimeoutError::Timeout)
                && el >= Duration::from_millis(100)
                && el < Duration::from_millis(600),
            format!("{res:?} after {el:?}"),
        ),
    ));
    r
}

static DROPS: AtomicUsize = AtomicUsize::new(0);

struct Noisy(u32);
impl Drop for Noisy {
    fn drop(&mut self) {
        DROPS.fetch_add(self.0 as usize, Ordering::SeqCst);
    }
}

thread_local! {
    // Initialised thread-locals (the TLS image): console run 1 found the loader placing the
    // block 8 bytes off lld's idea when its size is not a multiple of 16 or more.
    static IMG_A: Cell<u64> = const { Cell::new(0x1111_2222_3333_4444) };
    static IMG_B: Cell<[u32; 13]> = const { Cell::new([0xA5A5_0001, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 0xA5A5_000D]) };
    static IMG_C: Cell<u64> = const { Cell::new(0x5555_6666_7777_8888) };
    static COUNTER: Cell<u32> = const { Cell::new(0) };
    static NOISY: RefCell<Option<Noisy>> = const { RefCell::new(None) };
    static LAZY: Vec<u32> = (0..10).collect();
}

fn tls_image_ok() -> bool {
    IMG_A.get() == 0x1111_2222_3333_4444
        && IMG_B.get() == [0xA5A5_0001, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 0xA5A5_000D]
        && IMG_C.get() == 0x5555_6666_7777_8888
}

pub fn tls(_: &Config) -> R {
    let mut r = Vec::new();
    let here = tls_image_ok();
    let there = thread::spawn(tls_image_ok).join().unwrap_or(false);
    r.push(("init_image".into(), verdict(here && there, format!("initial values of three thread-locals: this thread {here}, a new thread {there} (A {:#x}, C {:#x})", IMG_A.get(), IMG_C.get()))));
    COUNTER.with(|c| c.set(7));
    let other = thread::spawn(|| {
        COUNTER.with(|c| {
            let before = c.get();
            c.set(99);
            before
        })
    })
    .join()
    .unwrap_or(1234);
    let mine = COUNTER.with(|c| c.get());
    r.push((
        "separate".into(),
        verdict(
            other == 0 && mine == 7,
            format!("a new thread saw {other}, this one keeps {mine}"),
        ),
    ));
    r.push((
        "lazy_init".into(),
        verdict(
            LAZY.with(|v| v.iter().sum::<u32>()) == 45,
            "a lazily built thread-local Vec".into(),
        ),
    ));
    DROPS.store(0, Ordering::SeqCst);
    let hs: Vec<_> = (1..=8)
        .map(|i| thread::spawn(move || NOISY.with(|n| *n.borrow_mut() = Some(Noisy(i)))))
        .collect();
    hs.into_iter().for_each(|h| drop(h.join()));
    let d = DROPS.load(Ordering::SeqCst);
    r.push((
        "destructors".into(),
        verdict(
            d == 36,
            format!("8 threads' thread-local values dropped at exit: sum {d} of 36"),
        ),
    ));
    r.push((
        "address".into(),
        Info(format!(
            "COUNTER at {:p} on this thread",
            COUNTER.with(|c| c as *const Cell<u32>)
        )),
    ));
    r
}
