//! Files and directories, sockets on the console itself and to the PC, name lookups.

use crate::{Config, Fail, Info, Outcome, Pass};
use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Read, Seek, SeekFrom, Write};
use std::net::{SocketAddr, TcpListener, TcpStream, ToSocketAddrs, UdpSocket};
use std::time::{Duration, Instant};

type R = Vec<(String, Outcome)>;

fn verdict(ok: bool, s: String) -> Outcome {
    if ok { Pass(s) } else { Fail(s) }
}

fn step<T>(
    r: &mut R,
    name: &str,
    res: std::io::Result<T>,
    ok: impl FnOnce(&T) -> (bool, String),
) -> Option<T> {
    match res {
        Ok(v) => {
            let (good, s) = ok(&v);
            r.push((name.into(), verdict(good, s)));
            Some(v)
        }
        Err(e) => {
            r.push((
                name.into(),
                Fail(format!(
                    "{e} ({:?}, os error {:?})",
                    e.kind(),
                    e.raw_os_error()
                )),
            ));
            None
        }
    }
}

pub fn fs(cfg: &Config) -> R {
    let mut r = Vec::new();
    let d = format!("{}/fs", cfg.scratch_dir);
    let _ = fs::remove_dir_all(&d);
    step(&mut r, "create_dir_all", fs::create_dir_all(&d), |_| {
        (true, d.clone())
    });
    let a = format!("{d}/a.txt");
    let b = format!("{d}/b.txt");
    let data: Vec<u8> = (0..100_000u32).map(|i| (i * 7 % 256) as u8).collect();
    step(&mut r, "write", fs::write(&a, &data), |_| {
        (true, "100000 bytes".into())
    });
    step(&mut r, "read", fs::read(&a), |v| {
        (
            v == &data,
            format!("{} bytes back, same: {}", v.len(), v == &data),
        )
    });
    step(
        &mut r,
        "append",
        OpenOptions::new()
            .append(true)
            .open(&a)
            .and_then(|mut f| f.write_all(b"tail").map(|_| ())),
        |_| (true, "4 bytes".into()),
    );
    step(&mut r, "metadata", fs::metadata(&a), |m| {
        let age = m.modified().ok().and_then(|t| t.elapsed().ok());
        (
            m.is_file() && m.len() == 100_004 && age.is_some_and(|a| a < Duration::from_secs(600)),
            format!(
                "len {}, file {}, modified {age:?} ago",
                m.len(),
                m.is_file()
            ),
        )
    });
    step(&mut r, "symlink_metadata", fs::symlink_metadata(&a), |m| {
        (
            m.is_file() && m.len() == 100_004,
            format!("len {} (lstat)", m.len()),
        )
    });
    step(
        &mut r,
        "seek_read",
        File::open(&a).and_then(|mut f| {
            f.seek(SeekFrom::Start(99_998))?;
            let mut s = String::new();
            f.read_to_string(&mut s).map(|_| s)
        }),
        |s| (s.ends_with("tail") && s.len() == 6, format!("{s:?}")),
    );
    step(
        &mut r,
        "set_len_sync",
        OpenOptions::new().write(true).open(&a).and_then(|f| {
            f.set_len(10)?;
            f.sync_all()?;
            f.metadata()
        }),
        |m| (m.len() == 10, format!("len {}", m.len())),
    );
    step(&mut r, "rename", fs::rename(&a, &b), |_| {
        (
            fs::metadata(&a).is_err() && fs::metadata(&b).is_ok(),
            "a.txt is b.txt now".into(),
        )
    });
    step(&mut r, "copy", fs::copy(&b, &a), |n| {
        (*n == 10, format!("{n} bytes"))
    });
    let e = OpenOptions::new().write(true).create_new(true).open(&a);
    r.push((
        "create_new_exists".into(),
        match e {
            Err(e) => verdict(
                e.kind() == ErrorKind::AlreadyExists,
                format!("{e} ({:?})", e.kind()),
            ),
            Ok(_) => Fail("opened a file that exists".into()),
        },
    ));
    let e = fs::read(format!("{d}/missing"));
    r.push((
        "not_found".into(),
        match e {
            Err(e) => verdict(e.kind() == ErrorKind::NotFound, format!("{e}")),
            Ok(_) => Fail("read a missing file".into()),
        },
    ));
    step(
        &mut r,
        "create_dir",
        fs::create_dir(format!("{d}/sub")),
        |_| (true, "sub".into()),
    );
    step(
        &mut r,
        "read_dir",
        fs::read_dir(&d).and_then(|rd| {
            rd.map(|e| {
                e.map(|e| {
                    (
                        e.file_name().to_string_lossy().into_owned(),
                        e.file_type().map(|t| t.is_dir()).unwrap_or(false),
                    )
                })
            })
            .collect::<Result<Vec<_>, _>>()
        }),
        |v| {
            let mut v = v.clone();
            v.sort();
            (
                v == [
                    ("a.txt".into(), false),
                    ("b.txt".into(), false),
                    ("sub".into(), true),
                ],
                format!("{v:?}"),
            )
        },
    );
    // The console refuses every way of duplicating a descriptor (runs 2 and 3: dup EPERM,
    // F_DUPFD and F_DUPFD_CLOEXEC EINVAL), so try_clone cannot work there: a fact, not a verdict.
    let tc = File::open(&b).and_then(|f| f.try_clone());
    r.push((
        "try_clone".into(),
        match (&tc, cfg!(target_vendor = "sony")) {
            (Ok(_), _) => Pass("a second descriptor of the file".into()),
            (Err(e), true) => Info(format!("{e}: the console duplicates no descriptor")),
            (Err(e), false) => Fail(format!("{e}")),
        },
    ));
    r.push((
        "canonicalize".into(),
        Info(format!("{:?}", fs::canonicalize(&b))),
    ));
    step(
        &mut r,
        "remove_file",
        fs::remove_file(&a).and_then(|_| fs::remove_file(&b)),
        |_| (true, "a.txt, b.txt".into()),
    );
    step(
        &mut r,
        "remove_dir",
        fs::remove_dir(format!("{d}/sub")),
        |_| (true, "sub".into()),
    );
    let _ = fs::write(format!("{d}/x"), b"x");
    let all = fs::remove_dir_all(&d);
    r.push((
        "remove_dir_all".into(),
        match all {
            Ok(()) => verdict(fs::metadata(&d).is_err(), "the tree is gone".into()),
            Err(e) => Info(format!(
                "{e} ({:?}) (std uses openat/unlinkat here, which libc.a lacks)",
                e.kind()
            )),
        },
    ));
    let _ = fs::remove_file(format!("{d}/x"));
    let _ = fs::remove_dir(&d);
    r
}

pub fn net_local(_: &Config) -> R {
    let mut r = Vec::new();
    let Some(l) = step(
        &mut r,
        "tcp_listen",
        TcpListener::bind("127.0.0.1:0"),
        |l| (l.local_addr().is_ok(), format!("{:?}", l.local_addr())),
    ) else {
        return r;
    };
    let at = l.local_addr().unwrap();
    let h = std::thread::spawn(move || -> std::io::Result<Vec<u8>> {
        let (mut s, _) = l.accept()?;
        let mut buf = vec![0u8; 5];
        s.read_exact(&mut buf)?;
        s.write_all(&buf)?;
        Ok(buf)
    });
    step(
        &mut r,
        "tcp_loopback",
        TcpStream::connect(at).and_then(|mut s| {
            s.set_nodelay(true)?;
            s.set_read_timeout(Some(Duration::from_secs(3)))?;
            s.write_all(b"hello")?;
            let mut back = [0u8; 5];
            s.read_exact(&mut back)?;
            Ok(back)
        }),
        |b| (b == b"hello", format!("{:?}", String::from_utf8_lossy(b))),
    );
    r.push((
        "tcp_accept".into(),
        match h.join() {
            Ok(Ok(b)) => verdict(b == b"hello", "accept (accept4) and echo".into()),
            Ok(Err(e)) => Fail(format!("{e}")),
            Err(_) => Fail("the accepting thread panicked".into()),
        },
    ));
    let (a, b) = (
        UdpSocket::bind("127.0.0.1:0"),
        UdpSocket::bind("127.0.0.1:0"),
    );
    if let (Ok(a), Ok(b)) = (a, b) {
        let _ = b.set_read_timeout(Some(Duration::from_secs(2)));
        let sent = a.send_to(b"dgram", b.local_addr().unwrap());
        let mut buf = [0u8; 16];
        let got = b.recv_from(&mut buf);
        r.push((
            "udp_loopback".into(),
            match (sent, got) {
                (Ok(5), Ok((5, from))) => verdict(
                    &buf[..5] == b"dgram" && from == a.local_addr().unwrap(),
                    format!("from {from}"),
                ),
                (s, g) => Fail(format!("send {s:?}, recv {g:?}")),
            },
        ));
        // std's set_nonblocking (FIONBIO; on the console compat answers it by SO_NBIO), then a
        // recv with nothing sent must answer WouldBlock at once, not after the read timeout (runs
        // 1 to 4 passed this on the timeout's EAGAIN while set_nonblocking had failed).
        let snb = b.set_nonblocking(true);
        let t = Instant::now();
        let wb = b.recv_from(&mut buf);
        let waited = t.elapsed();
        r.push((
            "nonblocking".into(),
            match (snb, wb) {
                (Err(e), _) => Fail(format!("set_nonblocking: {e}")),
                (Ok(()), Err(e)) => verdict(
                    e.kind() == ErrorKind::WouldBlock && waited < Duration::from_millis(100),
                    format!("{e} after {waited:?}"),
                ),
                (Ok(()), Ok(_)) => Fail("a datagram came from nowhere".into()),
            },
        ));
    } else {
        r.push((
            "udp_loopback".into(),
            Fail("cannot bind on 127.0.0.1".into()),
        ));
    }
    let v6 = UdpSocket::bind("[::1]:0");
    r.push((
        "ipv6".into(),
        Info(format!("bind [::1]:0: {:?}", v6.map(|s| s.local_addr()))),
    ));
    r
}

pub fn net_pc(cfg: &Config) -> R {
    let mut r = Vec::new();
    let tcp: SocketAddr = match format!("{}:{}", cfg.server, cfg.tcp_port).parse() {
        Ok(a) => a,
        Err(e) => {
            return vec![(
                "config".into(),
                Fail(format!("server {:?}: {e}", cfg.server)),
            )];
        }
    };
    let udp = SocketAddr::new(tcp.ip(), cfg.udp_port);
    let t = Instant::now();
    step(
        &mut r,
        "tcp_echo",
        TcpStream::connect_timeout(&tcp, Duration::from_secs(5)).and_then(|mut s| {
            s.set_read_timeout(Some(Duration::from_secs(5)))?;
            // 64 KiB in 4 KiB pieces, each read back before the next goes (no second
            // descriptor for a writer thread: the console has no dup).
            let msg: Vec<u8> = (0..65_536u32).map(|i| (i % 253) as u8).collect();
            let mut back = vec![0u8; msg.len()];
            for (w, b) in msg.chunks(4096).zip(back.chunks_mut(4096)) {
                s.write_all(w)?;
                s.read_exact(b)?;
            }
            let local = s.local_addr()?;
            s.shutdown(std::net::Shutdown::Both)?;
            Ok((back == msg, local, s.peer_addr()))
        }),
        |(same, local, peer)| {
            (
                *same,
                format!(
                    "64 KiB echoed by {tcp} in {:?}, same {same}, local {local}, peer {peer:?}",
                    t.elapsed()
                ),
            )
        },
    );
    let sock = UdpSocket::bind("0.0.0.0:0");
    if let Some(s) = step(&mut r, "udp_bind", sock, |s| {
        (true, format!("{:?}", s.local_addr()))
    }) {
        let _ = s.set_read_timeout(Some(Duration::from_secs(3)));
        let mut ok = 0;
        let mut last = String::new();
        for i in 0..20u32 {
            let msg = format!("udp-probe-{i}");
            let _ = s.send_to(msg.as_bytes(), udp);
            let mut buf = [0u8; 64];
            match s.recv_from(&mut buf) {
                Ok((n, from)) if &buf[..n] == msg.as_bytes() && from == udp => ok += 1,
                Ok((n, from)) => last = format!("{n} bytes from {from}"),
                Err(e) => last = format!("{e}"),
            }
        }
        r.push((
            "udp_echo".into(),
            verdict(
                ok >= 18,
                format!(
                    "{ok} of 20 datagrams echoed by {udp}{}",
                    if last.is_empty() {
                        String::new()
                    } else {
                        format!("; last trouble: {last}")
                    }
                ),
            ),
        ));
        let c = s
            .connect(udp)
            .and_then(|_| s.send(b"connected"))
            .and_then(|_| {
                let mut b = [0u8; 16];
                s.recv(&mut b).map(|n| b[..n].to_vec())
            });
        r.push((
            "udp_connected".into(),
            match c {
                Ok(b) => verdict(b == b"connected", "connect, send, recv".into()),
                Err(e) => Fail(format!("{e}")),
            },
        ));
    }
    r
}

pub fn dns(cfg: &Config) -> R {
    let mut r = Vec::new();
    let t = Instant::now();
    let n = format!("{}:4433", cfg.server)
        .to_socket_addrs()
        .map(|i| i.collect::<Vec<_>>());
    r.push((
        "numeric".into(),
        match n {
            Ok(v) => verdict(v.len() == 1 && v[0].port() == 4433, format!("{v:?}")),
            Err(e) => Fail(format!("{e}")),
        },
    ));
    for host in ["localhost:80", "example.com:443"] {
        let t1 = Instant::now();
        let res = host.to_socket_addrs().map(|i| i.collect::<Vec<_>>());
        let what = format!("{res:?} in {:?}", t1.elapsed());
        // localhost must resolve; a name on the internet passes when it does (it needs the
        // network's DNS), and says what came back when it does not.
        let o = match (&res, host.starts_with("localhost")) {
            (Ok(v), _)
                if !v.is_empty()
                    && v.iter().all(|a| {
                        a.port()
                            == if host.starts_with("localhost") {
                                80
                            } else {
                                443
                            }
                    }) =>
            {
                Pass(what)
            }
            (_, true) => Fail(what),
            _ => Info(what),
        };
        r.push((host.split(':').next().unwrap().replace('.', "_"), o));
    }
    let _ = t;
    #[cfg(all(target_os = "freebsd", target_vendor = "sony"))]
    {
        unsafe extern "C" {
            fn gm_ps4_net_state() -> i32;
        }
        let s = unsafe { gm_ps4_net_state() };
        r.push((
            "libscenet".into(),
            Info(match s {
                0 => "libSceNet not loaded (no name lookup needed DNS)".into(),
                1 => "libSceNet loaded, sceNetGetDnsInfo found".into(),
                -1 => "libSceNet did not load (sceKernelLoadStartModule failed)".into(),
                n => format!("libSceNet loaded but sceNetGetDnsInfo not found ({n})"),
            }),
        ));
    }
    r
}
