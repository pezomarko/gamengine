//! The PS4's second self-test (gate 1b's ground, ps4/rust/README.md): std's runtime start in a
//! Rust executable, ring's cryptography, a tokio runtime with its timers and sockets, and QUIC
//! through gm-net's own transport configuration to a PC. One line per case, `PASS`, `FAIL` or
//! `INFO`, to `selftest2.txt` in $GM_PS4_DIR or the working directory (the main shim sets it to
//! /data/gm-port/selftest2) and to the kernel log as `[gm-selftest2]` lines.
//!
//!   selftest2 [--server IP] [--tcp-port N] [--udp-port N] [--quic-port N] [--cert PATH]
//!   selftest2 --serve ADDR --cert-out PATH       the PC side: QUIC echo (streams, datagrams)
//!
//! On the console the arguments come from /data/gm-port/selftest2/args.txt (main shim).

use std::fs::File;
use std::io::Write;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use tokio::io::{AsyncReadExt, AsyncWriteExt};

static OUT: Mutex<Option<File>> = Mutex::new(None);
static FAILS: AtomicUsize = AtomicUsize::new(0);
static PROGRESS: AtomicI64 = AtomicI64::new(0);

#[cfg(all(target_os = "freebsd", target_vendor = "sony"))]
unsafe extern "C" {
    fn sceKernelDebugOutText(channel: i32, text: *const std::ffi::c_char, ...) -> i32;
}

fn klog(line: &str) {
    #[cfg(all(target_os = "freebsd", target_vendor = "sony"))]
    {
        let mut s = format!("[gm-selftest2] {line}\n").into_bytes();
        s.push(0);
        unsafe { sceKernelDebugOutText(0, s.as_ptr().cast()) };
    }
    #[cfg(not(all(target_os = "freebsd", target_vendor = "sony")))]
    eprintln!("[gm-selftest2] {line}");
}

fn emit(line: &str) {
    klog(line);
    if let Some(f) = OUT.lock().unwrap().as_mut() {
        let _ = f.write_all(format!("{line}\n").as_bytes());
    }
    PROGRESS.store(now_ms(), Ordering::SeqCst);
}

static START: OnceLock<Instant> = OnceLock::new();

/// Milliseconds since the first call (the watchdog's clock).
fn now_ms() -> i64 {
    START.get_or_init(Instant::now).elapsed().as_millis() as i64
}

fn check(name: &str, ok: bool, detail: String) {
    if !ok {
        FAILS.fetch_add(1, Ordering::SeqCst);
    }
    emit(&format!(
        "{} {name}: {detail}",
        if ok { "PASS" } else { "FAIL" }
    ));
}

fn info(name: &str, detail: String) {
    emit(&format!("INFO {name}: {detail}"));
}

thread_local! {
    static IMG_A: std::cell::Cell<u64> = const { std::cell::Cell::new(0x1111_2222_3333_4444) };
    static IMG_B: std::cell::Cell<[u32; 5]> = const { std::cell::Cell::new([0xA5A5_0001, 2, 3, 4, 0xA5A5_0005]) };
}

#[cfg(all(target_os = "freebsd", target_vendor = "sony"))]
fn kevent_emulated() -> i32 {
    unsafe extern "C" {
        fn gm_ps4_kevent_emulated() -> i32;
    }
    unsafe { gm_ps4_kevent_emulated() }
}

#[cfg(not(all(target_os = "freebsd", target_vendor = "sony")))]
fn kevent_emulated() -> i32 {
    0
}

/// What mio's Poll::new and Waker::new ask of the kernel on FreeBSD, step by step with the
/// kernel's own answers (console run 4: a tokio runtime with IO fails with EINVAL; one with
/// time only builds): kqueue(), fcntl(F_SETFD, FD_CLOEXEC) on it, then EVFILT_USER with
/// EV_ADD | EV_CLEAR | EV_RECEIPT for ident 0 (mio's waker; tokio's TOKEN_WAKEUP is 0) and for
/// ident 42 (the first self-test's case, which passes), then a NOTE_TRIGGER and a wait.
#[cfg(target_os = "freebsd")]
fn kqueue_steps() {
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct KEvent {
        ident: usize,
        filter: i16,
        flags: u16,
        fflags: u32,
        data: i64,
        udata: usize,
    }
    #[repr(C)]
    struct Ts {
        sec: i64,
        nsec: i64,
    }
    unsafe extern "C" {
        fn kqueue() -> i32;
        fn kevent(
            kq: i32,
            ch: *const KEvent,
            nch: i32,
            ev: *mut KEvent,
            nev: i32,
            t: *const Ts,
        ) -> i32;
        fn fcntl(fd: i32, cmd: i32, ...) -> i32;
        fn close(fd: i32) -> i32;
        fn __error() -> *mut i32;
    }
    const EVFILT_USER: i16 = -11;
    const EV_ADD: u16 = 0x1;
    const EV_CLEAR: u16 = 0x20;
    const EV_RECEIPT: u16 = 0x40;
    const EV_ERROR: u16 = 0x4000;
    const NOTE_TRIGGER: u32 = 0x0100_0000;
    let errno = || unsafe { *__error() };
    unsafe {
        let kq = kqueue();
        let ke = errno();
        let getfd = fcntl(kq, 1);
        let setfd = fcntl(kq, 2, 1i32);
        let se = if setfd < 0 { errno() } else { 0 };
        let getfd2 = fcntl(kq, 1);
        check(
            "mio.kqueue_cloexec",
            kq >= 0 && setfd == 0,
            format!(
                "kqueue() {kq} (errno {}), F_GETFD {getfd}, F_SETFD FD_CLOEXEC {setfd} (errno {se}), F_GETFD {getfd2}",
                if kq < 0 { ke } else { 0 }
            ),
        );
        for (name, ident, udata) in [
            ("mio.waker_ident0", 0usize, 0usize),
            ("mio.waker_ident42", 42, 42),
        ] {
            let ch = KEvent {
                ident,
                filter: EVFILT_USER,
                flags: EV_ADD | EV_CLEAR | EV_RECEIPT,
                fflags: 0,
                data: 0,
                udata,
            };
            let mut out = ch;
            out.flags = 0;
            out.data = -1;
            let n = kevent(kq, &ch, 1, &mut out, 1, std::ptr::null());
            let ne = if n < 0 { errno() } else { 0 };
            let receipt_ok = n == 1 && out.flags & EV_ERROR != 0 && out.data == 0;
            let trig = KEvent {
                ident,
                filter: EVFILT_USER,
                flags: 0,
                fflags: NOTE_TRIGGER,
                data: 0,
                udata,
            };
            let tn = kevent(kq, &trig, 1, std::ptr::null_mut(), 0, std::ptr::null());
            let te = if tn < 0 { errno() } else { 0 };
            let mut got = [KEvent {
                ident: 0,
                filter: 0,
                flags: 0,
                fflags: 0,
                data: 0,
                udata: 0,
            }; 4];
            let zero = Ts { sec: 0, nsec: 0 };
            let wn = kevent(kq, std::ptr::null(), 0, got.as_mut_ptr(), 4, &zero);
            let seen = (0..wn.max(0) as usize)
                .any(|i| got[i].filter == EVFILT_USER && got[i].ident == ident);
            check(
                name,
                receipt_ok && tn == 0 && seen,
                format!(
                    "add with receipt: {n} (errno {ne}), receipt flags {:#x} data {}; trigger {tn} (errno {te}); wait {wn}, seen {seen}",
                    out.flags, out.data
                ),
            );
        }
        close(kq);
    }
}

#[cfg(not(target_os = "freebsd"))]
fn kqueue_steps() {
    emit("INFO mio.kqueue: no kqueue on this system");
}

fn tls_image_ok() -> bool {
    IMG_A.get() == 0x1111_2222_3333_4444 && IMG_B.get() == [0xA5A5_0001, 2, 3, 4, 0xA5A5_0005]
}

struct Cfg {
    server: String,
    tcp_port: u16,
    udp_port: u16,
    quic_port: u16,
    cert: String,
}

fn ring_cases() {
    use ring::signature::KeyPair;
    use ring::{aead, agreement, digest, hmac, rand, signature};
    let d = digest::digest(&digest::SHA256, b"abc");
    let hex: String = d.as_ref().iter().map(|b| format!("{b:02x}")).collect();
    check(
        "ring.sha256",
        hex == "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        hex,
    );
    let k = hmac::Key::new(hmac::HMAC_SHA256, b"gm key");
    let tag = hmac::sign(&k, b"message");
    check(
        "ring.hmac",
        hmac::verify(&k, b"message", tag.as_ref()).is_ok()
            && hmac::verify(&k, b"messagf", tag.as_ref()).is_err(),
        "sign, verify, reject".into(),
    );
    for (name, alg) in [
        ("aes256gcm", &aead::AES_256_GCM),
        ("chacha20poly1305", &aead::CHACHA20_POLY1305),
    ] {
        let key = aead::LessSafeKey::new(aead::UnboundKey::new(alg, &[7u8; 32]).unwrap());
        let mut buf = b"the quick brown fox".to_vec();
        let sealed = key.seal_in_place_append_tag(
            aead::Nonce::assume_unique_for_key([1; 12]),
            aead::Aad::from(b"ad"),
            &mut buf,
        );
        let opened = sealed.ok().and_then(|_| {
            key.open_in_place(
                aead::Nonce::assume_unique_for_key([1; 12]),
                aead::Aad::from(b"ad"),
                &mut buf,
            )
            .ok()
            .map(|p| p.to_vec())
        });
        let mut big = vec![0u8; 16 << 20];
        let t = Instant::now();
        let _ = key.seal_in_place_separate_tag(
            aead::Nonce::assume_unique_for_key([2; 12]),
            aead::Aad::empty(),
            &mut big,
        );
        let mbs = 16.0 / t.elapsed().as_secs_f64();
        check(
            &format!("ring.{name}"),
            opened.as_deref() == Some(b"the quick brown fox".as_slice()),
            format!("seal and open; {mbs:.0} MB/s sealing"),
        );
    }
    let rng = rand::SystemRandom::new();
    let mut r = [0u8; 32];
    check(
        "ring.random",
        rand::SecureRandom::fill(&rng, &mut r).is_ok() && r != [0u8; 32],
        "SystemRandom".into(),
    );
    let a = agreement::EphemeralPrivateKey::generate(&agreement::X25519, &rng).unwrap();
    let b = agreement::EphemeralPrivateKey::generate(&agreement::X25519, &rng).unwrap();
    let (pa, pb) = (
        a.compute_public_key().unwrap(),
        b.compute_public_key().unwrap(),
    );
    let ka = agreement::agree_ephemeral(
        a,
        &agreement::UnparsedPublicKey::new(&agreement::X25519, pb.as_ref()),
        |k| k.to_vec(),
    );
    let kb = agreement::agree_ephemeral(
        b,
        &agreement::UnparsedPublicKey::new(&agreement::X25519, pa.as_ref()),
        |k| k.to_vec(),
    );
    check(
        "ring.x25519",
        ka.is_ok() && ka == kb,
        "two keys agree".into(),
    );
    let pkcs8 = signature::Ed25519KeyPair::generate_pkcs8(&rng).unwrap();
    let kp = signature::Ed25519KeyPair::from_pkcs8(pkcs8.as_ref()).unwrap();
    let sig = kp.sign(b"gm");
    let pk = signature::UnparsedPublicKey::new(&signature::ED25519, kp.public_key().as_ref());
    check(
        "ring.ed25519",
        pk.verify(b"gm", sig.as_ref()).is_ok() && pk.verify(b"gn", sig.as_ref()).is_err(),
        "sign, verify, reject".into(),
    );
    let alg = &signature::ECDSA_P256_SHA256_FIXED_SIGNING;
    let pkcs8 = signature::EcdsaKeyPair::generate_pkcs8(alg, &rng).unwrap();
    let kp = signature::EcdsaKeyPair::from_pkcs8(alg, pkcs8.as_ref(), &rng).unwrap();
    let sig = kp.sign(&rng, b"gm").unwrap();
    let pk = signature::UnparsedPublicKey::new(
        &signature::ECDSA_P256_SHA256_FIXED,
        kp.public_key().as_ref(),
    );
    check(
        "ring.ecdsa_p256",
        pk.verify(b"gm", sig.as_ref()).is_ok(),
        "sign, verify".into(),
    );
}

async fn tokio_cases(cfg: &Cfg) {
    let mut set = tokio::task::JoinSet::new();
    for i in 0..1000u64 {
        set.spawn(async move {
            tokio::task::yield_now().await;
            i
        });
    }
    let mut sum = 0;
    while let Some(r) = set.join_next().await {
        sum += r.unwrap_or(0);
    }
    check("tokio.tasks_1000", sum == 499_500, format!("sum {sum}"));
    let t = Instant::now();
    tokio::time::sleep(Duration::from_millis(100)).await;
    let el = t.elapsed();
    check(
        "tokio.sleep_100ms",
        el >= Duration::from_millis(100) && el < Duration::from_millis(400),
        format!("{el:?}"),
    );
    let t = Instant::now();
    let mut iv = tokio::time::interval(Duration::from_millis(20));
    for _ in 0..11 {
        iv.tick().await;
    }
    let el = t.elapsed();
    check(
        "tokio.interval_10x20ms",
        el >= Duration::from_millis(195) && el < Duration::from_millis(600),
        format!("{el:?}"),
    );
    let r = tokio::time::timeout(Duration::from_millis(50), std::future::pending::<()>()).await;
    check(
        "tokio.timeout",
        r.is_err(),
        "a pending future timed out".into(),
    );
    let (tx, mut rx) = tokio::sync::mpsc::channel::<u32>(8);
    tokio::spawn(async move {
        for i in 0..1000 {
            let _ = tx.send(i).await;
        }
    });
    let mut n = 0;
    while rx.recv().await.is_some() {
        n += 1;
    }
    check("tokio.mpsc", n == 1000, format!("{n} messages"));
    let b = tokio::task::spawn_blocking(|| std::thread::current().name().map(String::from)).await;
    check("tokio.spawn_blocking", b.is_ok(), format!("{b:?}"));

    let tcp = format!("{}:{}", cfg.server, cfg.tcp_port);
    let r = tokio::time::timeout(Duration::from_secs(5), async {
        let mut s = tokio::net::TcpStream::connect(&tcp).await?;
        s.set_nodelay(true)?;
        let msg: Vec<u8> = (0..65536u32).map(|i| (i % 251) as u8).collect();
        let (mut rd, mut wr) = s.split();
        let w = async { wr.write_all(&msg).await };
        let mut back = vec![0u8; msg.len()];
        let rr = async { rd.read_exact(&mut back).await };
        let (a, b) = tokio::join!(w, rr);
        a?;
        b?;
        std::io::Result::Ok(back == msg)
    })
    .await;
    check(
        "tokio.tcp_echo",
        matches!(r, Ok(Ok(true))),
        format!("64 KiB to {tcp}: {r:?}"),
    );
    let udp = format!("{}:{}", cfg.server, cfg.udp_port);
    let r = tokio::time::timeout(Duration::from_secs(5), async {
        let s = tokio::net::UdpSocket::bind("0.0.0.0:0").await?;
        s.connect(&udp).await?;
        let mut ok = 0;
        for i in 0..10u32 {
            let m = format!("tokio-udp-{i}");
            s.send(m.as_bytes()).await?;
            let mut b = [0u8; 64];
            if let Ok(Ok(n)) =
                tokio::time::timeout(Duration::from_millis(500), s.recv(&mut b)).await
            {
                if &b[..n] == m.as_bytes() {
                    ok += 1;
                }
            }
        }
        std::io::Result::Ok(ok)
    })
    .await;
    check(
        "tokio.udp_echo",
        matches!(r, Ok(Ok(n)) if n >= 9),
        format!("echoed of 10 by {udp}: {r:?}"),
    );
}

async fn quic_cases(cfg: &Cfg) {
    let cert_path = match std::env::var("GM_PS4_DIR") {
        Ok(d) if !cfg.cert.starts_with('/') => format!("{d}/{}", cfg.cert),
        _ => cfg.cert.clone(),
    };
    let cert = match std::fs::read(&cert_path) {
        Ok(c) => quinn::rustls::pki_types::CertificateDer::from(c),
        Err(e) => return check("quic.cert", false, format!("{cert_path}: {e}")),
    };
    let client = match gm_net::transport::client_config(&[cert]) {
        Ok(c) => c,
        Err(e) => return check("quic.client_config", false, format!("{e}")),
    };
    let addr: SocketAddr = match format!("{}:{}", cfg.server, cfg.quic_port).parse() {
        Ok(a) => a,
        Err(e) => return check("quic.addr", false, format!("{e}")),
    };
    let mut ep = match quinn::Endpoint::client("0.0.0.0:0".parse().unwrap()) {
        Ok(e) => e,
        Err(e) => return check("quic.endpoint", false, format!("{e}")),
    };
    ep.set_default_client_config(client);
    for round in 1..=2 {
        let t = Instant::now();
        let conn = match ep.connect(addr, gm_net::transport::SERVER_NAME) {
            Ok(c) => tokio::time::timeout(Duration::from_secs(10), c).await,
            Err(e) => return check("quic.connect", false, format!("{e}")),
        };
        let conn = match conn {
            Ok(Ok(c)) => c,
            other => {
                return check(
                    &format!("quic.handshake_{round}"),
                    false,
                    format!("{addr}: {other:?}"),
                );
            }
        };
        check(
            &format!("quic.handshake_{round}"),
            true,
            format!("{addr} in {:?}", t.elapsed()),
        );
        let r = tokio::time::timeout(Duration::from_secs(10), async {
            let (mut send, mut recv) = conn.open_bi().await?;
            let msg: Vec<u8> = (0..262_144u32).map(|i| (i % 249) as u8).collect();
            send.write_all(&msg).await?;
            send.finish()?;
            let back = recv.read_to_end(1 << 20).await?;
            anyhow_ok(back == msg)
        })
        .await;
        check(
            &format!("quic.stream_echo_{round}"),
            matches!(r, Ok(Ok(true))),
            format!("256 KiB: {r:?}"),
        );
        let mut got = 0;
        let t = Instant::now();
        for i in 0..200u32 {
            let _ = conn.send_datagram(
                format!("dgram-{i:04}-{}", "x".repeat(80))
                    .into_bytes()
                    .into(),
            );
            if i % 20 == 19 {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        }
        while got < 200 {
            match tokio::time::timeout(Duration::from_secs(2), conn.read_datagram()).await {
                Ok(Ok(_)) => got += 1,
                _ => break,
            }
        }
        check(
            &format!("quic.datagrams_{round}"),
            got >= 190,
            format!("{got} of 200 echoed in {:?}", t.elapsed()),
        );
        let st = conn.stats();
        info(
            &format!("quic.stats_{round}"),
            format!(
                "rtt {:?}, sent {} packets, lost {}, cwnd {}",
                conn.rtt(),
                st.path.sent_packets,
                st.path.lost_packets,
                st.path.cwnd
            ),
        );
        conn.close(0u32.into(), b"done");
    }
    let r = tokio::time::timeout(Duration::from_secs(5), ep.wait_idle()).await;
    check("quic.close", r.is_ok(), "endpoint idle after close".into());
}

fn anyhow_ok(v: bool) -> Result<bool, Box<dyn std::error::Error + Send + Sync>> {
    Ok(v)
}

fn parse() -> Result<(Option<(String, String)>, Cfg), String> {
    let mut cfg = Cfg {
        server: "192.168.1.20".into(),
        tcp_port: 47101,
        udp_port: 47102,
        quic_port: 47103,
        cert: "quic-cert.der".into(),
    };
    let mut serve = None;
    let mut cert_out = String::from("quic-cert.der");
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        let mut v = || it.next().ok_or(format!("{a} needs a value"));
        match a.as_str() {
            "--server" => cfg.server = v()?,
            "--tcp-port" => cfg.tcp_port = v()?.parse().map_err(|e| format!("{e}"))?,
            "--udp-port" => cfg.udp_port = v()?.parse().map_err(|e| format!("{e}"))?,
            "--quic-port" => cfg.quic_port = v()?.parse().map_err(|e| format!("{e}"))?,
            "--cert" => cfg.cert = v()?,
            "--serve" => serve = Some(v()?),
            "--cert-out" => cert_out = v()?,
            _ => return Err(format!("unknown argument {a}")),
        }
    }
    Ok((serve.map(|s| (s, cert_out)), cfg))
}

async fn serve(addr: String, cert_out: String) {
    let id = gm_net::transport::Identity::generate(&["localhost"]).expect("identity");
    std::fs::write(&cert_out, id.cert_der()).expect("cert-out");
    let ep = quinn::Endpoint::server(
        gm_net::transport::server_config(&id).expect("server config"),
        addr.parse().expect("--serve ADDR"),
    )
    .expect("bind");
    println!("selftest2 --serve: QUIC echo on {addr}, certificate in {cert_out}");
    while let Some(inc) = ep.accept().await {
        tokio::spawn(async move {
            let Ok(conn) = inc.await else { return };
            println!("{:?}: connected", conn.remote_address());
            let c2 = conn.clone();
            tokio::spawn(async move {
                while let Ok(d) = c2.read_datagram().await {
                    let _ = c2.send_datagram(d);
                }
            });
            while let Ok((mut send, mut recv)) = conn.accept_bi().await {
                tokio::spawn(async move {
                    if let Ok(b) = recv.read_to_end(1 << 20).await {
                        let _ = send.write_all(&b).await;
                        let _ = send.finish();
                        let _ = send.stopped().await;
                        println!("stream of {} bytes echoed", b.len());
                    }
                });
            }
            println!("{:?}: closed", conn.remote_address());
        });
    }
}

fn main() {
    let (serve_args, cfg) = match parse() {
        Ok(x) => x,
        Err(e) => {
            eprintln!("selftest2: {e}");
            std::process::exit(2);
        }
    };
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .enable_all()
        .build();
    if let Some((addr, cert_out)) = serve_args {
        rt.expect("runtime").block_on(serve(addr, cert_out));
        return;
    }
    // On the console relative paths do not work: the main shim names the program's folder.
    let dir = std::env::var("GM_PS4_DIR").unwrap_or_else(|_| ".".into());
    *OUT.lock().unwrap() = File::create(format!("{dir}/selftest2.txt")).ok();
    emit(&format!(
        "INFO start: gm-ps4-selftest2 {}, args {:?}, cwd {:?}, exe {:?}",
        env!("CARGO_PKG_VERSION"),
        std::env::args().collect::<Vec<_>>(),
        std::env::current_dir(),
        std::env::current_exe()
    ));
    check(
        "std.runtime_start",
        true,
        "std's runtime start (rt::init: stack guard, signal handlers) returned into main".into(),
    );
    let here = tls_image_ok();
    let there = std::thread::spawn(tls_image_ok).join().unwrap_or(false);
    check(
        "std.tls_image",
        here && there,
        format!("initial values of thread-locals: main {here}, a new thread {there}"),
    );
    info(
        "std.parallelism",
        format!("{:?}", std::thread::available_parallelism()),
    );
    // A watchdog: no new line for 60 s ends the test with a line saying where it stopped.
    std::thread::spawn(|| {
        loop {
            std::thread::sleep(Duration::from_secs(5));
            if now_ms() - PROGRESS.load(Ordering::SeqCst) > 60_000 {
                emit("FAIL watchdog: no progress for 60 s; stopping");
                std::process::exit(3);
            }
        }
    });
    ring_cases();
    kqueue_steps();
    // Which part of a runtime the console refuses, if one is refused (runs 2, 3: EINVAL).
    for (name, b) in [
        (
            "tokio.bisect_current_thread_bare",
            tokio::runtime::Builder::new_current_thread().build(),
        ),
        (
            "tokio.bisect_current_thread_time",
            tokio::runtime::Builder::new_current_thread()
                .enable_time()
                .build(),
        ),
        (
            "tokio.bisect_current_thread_io",
            tokio::runtime::Builder::new_current_thread()
                .enable_io()
                .build(),
        ),
    ] {
        check(
            name,
            b.is_ok(),
            b.map(|_| "built".to_string())
                .unwrap_or_else(|e| format!("{e}")),
        );
    }
    match rt {
        Ok(rt) => {
            check(
                "tokio.runtime",
                true,
                format!(
                    "multi-thread runtime with 4 workers (compat emulated EV_RECEIPT {} time(s))",
                    kevent_emulated()
                ),
            );
            rt.block_on(async {
                tokio_cases(&cfg).await;
                quic_cases(&cfg).await;
            });
        }
        Err(e) => check(
            "tokio.runtime",
            false,
            format!(
                "{e} (compat emulated EV_RECEIPT {} time(s))",
                kevent_emulated()
            ),
        ),
    }
    let fails = FAILS.load(Ordering::SeqCst);
    emit(&format!("INFO end: {fails} FAIL line(s)"));
    std::process::exit(if fails == 0 { 0 } else { 1 });
}
