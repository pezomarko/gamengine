//! The libc crate's layouts against what the console's kernel and libraries really write:
//! every probe fills a zeroed buffer larger than the Rust struct, then reads the value it
//! knows to be there at the offset the Rust struct says, and checks that nothing was written
//! past the struct's end. The raw bytes go out as INFO lines, so a wrong layout can be read off
//! the results file without a second run.

#[cfg(not(target_os = "freebsd"))]
use crate::Skip;
use crate::{Fail, Info, Outcome, Pass};
use std::ffi::CString;
use std::mem::{offset_of, size_of, zeroed};

type R = Vec<(String, Outcome)>;

fn hex(b: &[u8]) -> String {
    b.iter()
        .map(|x| format!("{x:02x}"))
        .collect::<Vec<_>>()
        .join("")
}

fn errno() -> i32 {
    std::io::Error::last_os_error().raw_os_error().unwrap_or(-1)
}

#[repr(C, align(16))]
struct Buf([u8; 512]);

fn rd_u64(b: &[u8], off: usize) -> u64 {
    u64::from_le_bytes(b[off..off + 8].try_into().unwrap())
}
fn rd_u16(b: &[u8], off: usize) -> u16 {
    u16::from_le_bytes(b[off..off + 2].try_into().unwrap())
}

const STAT_FILE_SIZE: usize = 12345;

fn stat_probe(which: &str, path: &str, r: &mut R) {
    let c = CString::new(path).unwrap();
    let mut buf = Buf([0; 512]);
    let p = buf.0.as_mut_ptr() as *mut libc::stat;
    let rc = unsafe {
        match which {
            "stat" => libc::stat(c.as_ptr(), p),
            "lstat" => libc::lstat(c.as_ptr(), p),
            _ => {
                let fd = libc::open(c.as_ptr(), libc::O_RDONLY | libc::O_CLOEXEC);
                let rc = libc::fstat(fd, p);
                libc::close(fd);
                rc
            }
        }
    };
    if rc != 0 {
        r.push((
            which.into(),
            Fail(format!("returned {rc}, errno {}", errno())),
        ));
        return;
    }
    let b = &buf.0;
    let n = size_of::<libc::stat>();
    let past = b[n..].iter().position(|&x| x != 0);
    let size_at = offset_of!(libc::stat, st_size);
    let found: Vec<usize> = (0..256)
        .step_by(8)
        .filter(|&o| rd_u64(b, o) == STAT_FILE_SIZE as u64)
        .collect();
    let mode = rd_u16(b, offset_of!(libc::stat, st_mode));
    let nlink = rd_u16(b, offset_of!(libc::stat, st_nlink));
    let st: libc::stat = unsafe { std::ptr::read(p) };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let mtime_ok = (st.st_mtime - now).abs() < 86400;
    let ok = past.is_none()
        && found == [size_at]
        && st.st_size == STAT_FILE_SIZE as i64
        && (mode as u32 & libc::S_IFMT as u32) == libc::S_IFREG as u32
        && (nlink == 1 || (which != "fstat" && nlink == 0))
        && mtime_ok;
    let detail = format!(
        "size {} at offset {size_at} (12345 found at {found:?}), mode {mode:o}, nlink {nlink}, \
         blksize {}, mtime {} ({}), written past the {n}-byte struct: {}",
        st.st_size,
        st.st_blksize,
        st.st_mtime,
        if mtime_ok { "today" } else { "not today" },
        past.map_or("no".to_string(), |o| format!("yes, at {}", n + o))
    ) + if nlink == 0 && which != "fstat" {
        " (the console's stat by path leaves st_dev, st_ino and st_nlink 0; fstat fills them)"
    } else {
        ""
    };
    r.push((which.into(), if ok { Pass(detail) } else { Fail(detail) }));
    r.push((format!("{which}_raw"), Info(hex(&b[..n + 16]))));
}

fn stat_cases(cfg: &crate::Config, r: &mut R) {
    let path = format!("{}/stat-probe.bin", cfg.scratch_dir);
    let _ = std::fs::create_dir_all(&cfg.scratch_dir);
    if let Err(e) = std::fs::write(&path, vec![7u8; STAT_FILE_SIZE]) {
        r.push(("stat".into(), Fail(format!("cannot write {path}: {e}"))));
        return;
    }
    for which in ["stat", "fstat", "lstat"] {
        stat_probe(which, &path, r);
    }
    let _ = std::fs::remove_file(&path);
}

fn dirent_case(cfg: &crate::Config, r: &mut R) {
    let dir = format!("{}/dirent-probe", cfg.scratch_dir);
    let _ = std::fs::remove_dir_all(&dir);
    let names = [
        "a1",
        "bb22",
        "ccc333",
        "a-name-of-forty-characters-0123456789ab",
    ];
    let made = std::fs::create_dir_all(&dir).and_then(|_| {
        names
            .iter()
            .try_for_each(|n| std::fs::write(format!("{dir}/{n}"), n))
    });
    if let Err(e) = made {
        r.push(("dirent".into(), Fail(format!("cannot make {dir}: {e}"))));
        return;
    }
    let mut got: Vec<(String, bool)> = match std::fs::read_dir(&dir) {
        Ok(rd) => rd
            .filter_map(|e| e.ok())
            .map(|e| {
                (
                    e.file_name().to_string_lossy().into_owned(),
                    e.file_type().map(|t| t.is_file()).unwrap_or(false),
                )
            })
            .collect(),
        Err(e) => {
            r.push(("dirent".into(), Fail(format!("read_dir: {e}"))));
            return;
        }
    };
    got.sort();
    let mut want: Vec<(String, bool)> = names.iter().map(|n| (n.to_string(), true)).collect();
    want.sort();
    let detail = format!("read_dir gave {got:?}");
    r.push((
        "dirent".into(),
        if got == want {
            Pass(detail)
        } else {
            Fail(detail)
        },
    ));
    for n in names {
        let _ = std::fs::remove_file(format!("{dir}/{n}"));
    }
    let _ = std::fs::remove_dir(&dir);
}

fn sockname_case(r: &mut R) {
    unsafe {
        let s = libc::socket(libc::AF_INET, libc::SOCK_DGRAM, 0);
        if s < 0 {
            r.push((
                "getsockname".into(),
                Fail(format!("socket: errno {}", errno())),
            ));
            return;
        }
        let mut sin: libc::sockaddr_in = zeroed();
        #[cfg(target_os = "freebsd")]
        {
            sin.sin_len = size_of::<libc::sockaddr_in>() as u8;
        }
        sin.sin_family = libc::AF_INET as _;
        sin.sin_addr.s_addr = u32::from_ne_bytes([127, 0, 0, 1]);
        if libc::bind(
            s,
            &sin as *const _ as *const libc::sockaddr,
            size_of::<libc::sockaddr_in>() as u32,
        ) != 0
        {
            r.push((
                "getsockname".into(),
                Fail(format!("bind 127.0.0.1:0: errno {}", errno())),
            ));
            libc::close(s);
            return;
        }
        let mut buf = Buf([0; 512]);
        let mut len: libc::socklen_t = 128;
        let rc = libc::getsockname(s, buf.0.as_mut_ptr() as *mut libc::sockaddr, &mut len);
        libc::close(s);
        let b = &buf.0;
        let port = u16::from_be_bytes([b[2], b[3]]);
        // BSD: a length byte, then a one-byte family; Linux: a two-byte family.
        let (sa_len, family) = if cfg!(target_os = "freebsd") {
            (b[0] as u32, b[1] as i32)
        } else {
            (16, rd_u16(b, 0) as i32)
        };
        let ok = rc == 0
            && len == 16
            && sa_len == 16
            && family == libc::AF_INET
            && port != 0
            && b[4..8] == [127, 0, 0, 1];
        let detail = format!(
            "rc {rc}, len {len}, sa_len {sa_len}, family {family}, port {port}, raw {}",
            hex(&b[..16])
        );
        r.push((
            "getsockname".into(),
            if ok { Pass(detail) } else { Fail(detail) },
        ));
    }
    match std::net::UdpSocket::bind("127.0.0.1:0").and_then(|s| s.local_addr()) {
        Ok(a) if a.ip().is_loopback() && a.port() != 0 => {
            r.push(("udp_local_addr".into(), Pass(format!("std sees {a}"))))
        }
        Ok(a) => r.push(("udp_local_addr".into(), Fail(format!("std sees {a}")))),
        Err(e) => r.push(("udp_local_addr".into(), Fail(format!("{e}")))),
    }
}

fn addrinfo_case(r: &mut R) {
    unsafe {
        let mut hints: libc::addrinfo = zeroed();
        hints.ai_flags = libc::AI_NUMERICHOST;
        hints.ai_family = libc::AF_INET;
        hints.ai_socktype = libc::SOCK_DGRAM;
        let mut res: *mut libc::addrinfo = std::ptr::null_mut();
        let host = CString::new("127.0.0.1").unwrap();
        let serv = CString::new("4433").unwrap();
        let rc = libc::getaddrinfo(host.as_ptr(), serv.as_ptr(), &hints, &mut res);
        if rc != 0 || res.is_null() {
            r.push((
                "getaddrinfo".into(),
                Fail(format!("getaddrinfo(127.0.0.1, 4433) = {rc}")),
            ));
            return;
        }
        let raw = std::slice::from_raw_parts(res as *const u8, size_of::<libc::addrinfo>());
        let ai = &*res;
        let detail;
        let ok = if ai.ai_addr.is_null() {
            detail = format!(
                "ai_addr is null; addrlen {}; raw {}",
                ai.ai_addrlen,
                hex(raw)
            );
            false
        } else {
            let sin = &*(ai.ai_addr as *const libc::sockaddr_in);
            let port = u16::from_be(sin.sin_port);
            let ip = sin.sin_addr.s_addr.to_ne_bytes();
            detail = format!(
                "addrlen {}, family {}, port {port}, addr {ip:?}, canonname null: {}, raw {}",
                ai.ai_addrlen,
                sin.sin_family,
                ai.ai_canonname.is_null(),
                hex(raw)
            );
            ai.ai_addrlen == 16
                && sin.sin_family as i32 == libc::AF_INET
                && port == 4433
                && ip == [127, 0, 0, 1]
        };
        libc::freeaddrinfo(res);
        r.push((
            "getaddrinfo".into(),
            if ok { Pass(detail) } else { Fail(detail) },
        ));
    }
}

#[cfg(not(target_os = "freebsd"))]
fn kevent_case(r: &mut R) {
    r.push(("kevent".into(), Skip("kqueue is BSD's".into())));
}

#[cfg(target_os = "freebsd")]
fn kevent_case(r: &mut R) {
    unsafe {
        let kq = libc::kqueue();
        let mut fds = [0i32; 2];
        if kq < 0 || libc::pipe(fds.as_mut_ptr()) != 0 {
            r.push((
                "kevent_read".into(),
                Fail(format!("kqueue {kq} / pipe: errno {}", errno())),
            ));
            return;
        }
        let mut ch: libc::kevent = zeroed();
        ch.ident = fds[0] as usize;
        ch.filter = libc::EVFILT_READ;
        ch.flags = libc::EV_ADD;
        ch.udata = 0x1234 as *mut _;
        let rc = libc::kevent(kq, &ch, 1, std::ptr::null_mut(), 0, std::ptr::null());
        libc::write(fds[1], b"abc".as_ptr().cast(), 3);
        let mut buf = Buf([0; 512]);
        let ts = libc::timespec {
            tv_sec: 1,
            tv_nsec: 0,
        };
        let n = libc::kevent(
            kq,
            std::ptr::null(),
            0,
            buf.0.as_mut_ptr() as *mut libc::kevent,
            4,
            &ts,
        );
        let ev: libc::kevent = std::ptr::read(buf.0.as_ptr() as *const libc::kevent);
        let ok = rc == 0
            && n == 1
            && ev.ident == fds[0] as usize
            && ev.filter == libc::EVFILT_READ
            && ev.data == 3
            && ev.udata as usize == 0x1234;
        let detail = format!(
            "register {rc}, wait {n} event(s): ident {} filter {} flags {:#x} data {} udata {:#x}; raw {}",
            ev.ident,
            ev.filter,
            ev.flags,
            ev.data,
            ev.udata as usize,
            hex(&buf.0[..size_of::<libc::kevent>() + 8])
        );
        r.push((
            "kevent_read".into(),
            if ok { Pass(detail) } else { Fail(detail) },
        ));

        // mio's waker on FreeBSD (tokio's wake-up) is an EVFILT_USER event.
        let mut u: libc::kevent = zeroed();
        u.ident = 42;
        u.filter = libc::EVFILT_USER;
        u.flags = libc::EV_ADD | libc::EV_CLEAR;
        let rc1 = libc::kevent(kq, &u, 1, std::ptr::null_mut(), 0, std::ptr::null());
        let e1 = errno();
        u.flags = 0;
        u.fflags = libc::NOTE_TRIGGER;
        let rc2 = libc::kevent(kq, &u, 1, std::ptr::null_mut(), 0, std::ptr::null());
        let mut out: [libc::kevent; 4] = zeroed();
        let n2 = libc::kevent(kq, std::ptr::null(), 0, out.as_mut_ptr(), 4, &ts);
        let got = out[..n2.max(0) as usize]
            .iter()
            .any(|e| e.filter == libc::EVFILT_USER && e.ident == 42);
        let detail =
            format!("add {rc1} (errno {e1}), trigger {rc2}, wait {n2}, user event seen: {got}");
        r.push((
            "kevent_user".into(),
            if rc1 == 0 && rc2 == 0 && got {
                Pass(detail)
            } else {
                Fail(detail)
            },
        ));

        // mio's way (tokio): every change with EV_RECEIPT, the receipts read back into the same
        // array (run 2: a tokio runtime would not build, EINVAL).
        let mut ch = [zeroed::<libc::kevent>(); 2];
        ch[0].ident = 43;
        ch[0].filter = libc::EVFILT_USER;
        ch[0].flags = libc::EV_ADD | libc::EV_CLEAR | libc::EV_RECEIPT;
        ch[1].ident = fds[0] as usize;
        ch[1].filter = libc::EVFILT_READ;
        ch[1].flags = libc::EV_ADD | libc::EV_CLEAR | libc::EV_RECEIPT;
        let n3 = libc::kevent(kq, ch.as_ptr(), 2, ch.as_mut_ptr(), 2, std::ptr::null());
        let e3 = errno();
        let receipts = n3 == 2
            && ch
                .iter()
                .all(|e| e.flags & libc::EV_ERROR != 0 && e.data == 0);
        #[cfg(all(target_os = "freebsd", target_vendor = "sony"))]
        let emulated = {
            unsafe extern "C" {
                fn gm_ps4_kevent_emulated() -> i32;
            }
            gm_ps4_kevent_emulated()
        };
        #[cfg(not(all(target_os = "freebsd", target_vendor = "sony")))]
        let emulated = 0;
        let detail = format!(
            "kevent with EV_RECEIPT: {n3} (errno {e3}), receipts {:?}, compat emulated it {emulated} time(s)",
            ch.iter().map(|e| (e.flags, e.data)).collect::<Vec<_>>()
        );
        r.push((
            "kevent_receipt".into(),
            if receipts { Pass(detail) } else { Fail(detail) },
        ));

        let mut p = libc::pollfd {
            fd: fds[0],
            events: libc::POLLIN,
            revents: 0,
        };
        let pn = libc::poll(&mut p, 1, 1000);
        let detail = format!("poll {pn}, revents {:#x}", p.revents);
        r.push((
            "poll".into(),
            if pn == 1 && p.revents & libc::POLLIN != 0 {
                Pass(detail)
            } else {
                Fail(detail)
            },
        ));
        libc::close(fds[0]);
        libc::close(fds[1]);
        libc::close(kq);
    }
}

/// quinn-udp's FreeBSD path: the destination address and the TOS byte of a datagram in
/// control messages of recvmsg, and an IP_TOS control message on sendmsg.
#[cfg(not(target_os = "freebsd"))]
fn cmsg_case(r: &mut R) {
    r.push((
        "recvmsg_cmsg".into(),
        Skip("IP_RECVDSTADDR is BSD's".into()),
    ));
}

#[cfg(target_os = "freebsd")]
fn cmsg_case(r: &mut R) {
    unsafe {
        let rx = std::net::UdpSocket::bind("127.0.0.1:0");
        let tx = std::net::UdpSocket::bind("127.0.0.1:0");
        let (Ok(rx), Ok(tx)) = (rx, tx) else {
            r.push((
                "recvmsg_cmsg".into(),
                Fail("cannot bind two UDP sockets on 127.0.0.1".into()),
            ));
            return;
        };
        use std::os::fd::AsRawFd;
        let one: libc::c_int = 1;
        let o1 = libc::setsockopt(
            rx.as_raw_fd(),
            libc::IPPROTO_IP,
            libc::IP_RECVDSTADDR,
            &one as *const _ as *const _,
            4,
        );
        let o2 = libc::setsockopt(
            rx.as_raw_fd(),
            libc::IPPROTO_IP,
            libc::IP_RECVTOS,
            &one as *const _ as *const _,
            4,
        );
        let to = rx.local_addr().unwrap();

        // sendmsg with an IP_TOS control message (ECT(0), as quinn sends).
        let mut dst: libc::sockaddr_in = zeroed();
        dst.sin_len = 16;
        dst.sin_family = libc::AF_INET as u8;
        dst.sin_port = to.port().to_be();
        dst.sin_addr.s_addr = u32::from_ne_bytes([127, 0, 0, 1]);
        let mut payload = *b"cmsg-probe";
        let mut iov = libc::iovec {
            iov_base: payload.as_mut_ptr().cast(),
            iov_len: payload.len(),
        };
        let mut ctl = [0u64; 8];
        let mut m: libc::msghdr = zeroed();
        m.msg_name = &mut dst as *mut _ as *mut _;
        m.msg_namelen = 16;
        m.msg_iov = &mut iov;
        m.msg_iovlen = 1;
        m.msg_control = ctl.as_mut_ptr().cast();
        m.msg_controllen = libc::CMSG_SPACE(size_of::<libc::c_int>() as u32) as _;
        let c = libc::CMSG_FIRSTHDR(&m);
        (*c).cmsg_level = libc::IPPROTO_IP;
        (*c).cmsg_type = libc::IP_TOS;
        (*c).cmsg_len = libc::CMSG_LEN(size_of::<libc::c_int>() as u32) as _;
        *(libc::CMSG_DATA(c) as *mut libc::c_int) = 0x02;
        let sent = libc::sendmsg(tx.as_raw_fd(), &m, 0);
        let sent_errno = errno();
        if sent < 0 {
            // Without the control message, so that the receive side is still tested.
            m.msg_control = std::ptr::null_mut();
            m.msg_controllen = 0;
            libc::sendmsg(tx.as_raw_fd(), &m, 0);
        }
        r.push((
            "sendmsg_tos".into(),
            if sent == payload.len() as isize {
                Pass(format!("sent {sent} bytes with IP_TOS 2"))
            } else {
                Fail(format!("sendmsg = {sent}, errno {sent_errno}"))
            },
        ));

        let mut rbuf = [0u8; 64];
        let mut riov = libc::iovec {
            iov_base: rbuf.as_mut_ptr().cast(),
            iov_len: rbuf.len(),
        };
        let mut rctl = Buf([0; 512]);
        let mut from: libc::sockaddr_in = zeroed();
        let mut rm: libc::msghdr = zeroed();
        rm.msg_name = &mut from as *mut _ as *mut _;
        rm.msg_namelen = 16;
        rm.msg_iov = &mut riov;
        rm.msg_iovlen = 1;
        rm.msg_control = rctl.0.as_mut_ptr().cast();
        rm.msg_controllen = 256;
        let _ = rx.set_read_timeout(Some(std::time::Duration::from_secs(2)));
        let got = libc::recvmsg(rx.as_raw_fd(), &mut rm, 0);
        let mut seen = Vec::new();
        let (mut dst_ok, mut tos) = (false, None);
        if got > 0 {
            let mut c = libc::CMSG_FIRSTHDR(&rm);
            while !c.is_null() {
                let (lvl, ty, len) = ((*c).cmsg_level, (*c).cmsg_type, (*c).cmsg_len);
                seen.push(format!("({lvl},{ty},len {len})"));
                if lvl == libc::IPPROTO_IP && ty == libc::IP_RECVDSTADDR {
                    dst_ok = *(libc::CMSG_DATA(c) as *const [u8; 4]) == [127, 0, 0, 1];
                }
                if lvl == libc::IPPROTO_IP && ty == libc::IP_RECVTOS {
                    tos = Some(*libc::CMSG_DATA(c));
                }
                c = libc::CMSG_NXTHDR(&rm, c);
            }
        }
        let detail = format!(
            "setsockopt {o1}/{o2}, recvmsg {got} (errno {}), controllen {}, flags {:#x}, cmsgs {}, dst 127.0.0.1: {dst_ok}, tos {tos:?}, raw {}",
            errno(),
            rm.msg_controllen,
            rm.msg_flags,
            seen.join(" "),
            hex(&rctl.0[..(rm.msg_controllen as usize).min(64)])
        );
        let ok = o1 == 0 && o2 == 0 && got == payload.len() as isize && dst_ok && tos.is_some();
        r.push((
            "recvmsg_cmsg".into(),
            if ok { Pass(detail) } else { Fail(detail) },
        ));
    }
}

fn signal_cases(r: &mut R) {
    unsafe {
        let mut old: libc::sigaction = zeroed();
        let rc = libc::sigaction(libc::SIGSEGV, std::ptr::null(), &mut old);
        r.push((
            "sigaction".into(),
            if rc == 0 {
                Pass(format!(
                    "SIGSEGV handler {:#x}, flags {:#x}",
                    old.sa_sigaction, old.sa_flags
                ))
            } else {
                Fail(format!("errno {}", errno()))
            },
        ));
        let mut buf = Buf([0; 512]);
        let rc = libc::sigaltstack(std::ptr::null(), buf.0.as_mut_ptr() as *mut libc::stack_t);
        let st: libc::stack_t = std::ptr::read(buf.0.as_ptr() as *const libc::stack_t);
        let detail = format!(
            "rc {rc}, sp {:#x}, size {}, flags {:#x}, raw {}",
            st.ss_sp as usize,
            st.ss_size,
            st.ss_flags,
            hex(&buf.0[..32])
        );
        r.push((
            "sigaltstack".into(),
            if rc == 0 { Pass(detail) } else { Fail(detail) },
        ));
    }
}

fn misc_cases(r: &mut R) {
    unsafe {
        let ps = libc::sysconf(libc::_SC_PAGESIZE);
        #[cfg(target_os = "freebsd")]
        let gp = libc::getpagesize();
        #[cfg(not(target_os = "freebsd"))]
        let gp = ps as i32;
        let detail = format!("sysconf(_SC_PAGESIZE) {ps}, getpagesize {gp}");
        r.push((
            "pagesize".into(),
            if ps > 0 && ps == gp as libc::c_long && (ps & (ps - 1)) == 0 {
                Pass(detail)
            } else {
                Fail(detail)
            },
        ));

        let c = CString::new("/nonexistent-gm-selftest").unwrap();
        let fd = libc::open(c.as_ptr(), libc::O_RDONLY);
        let e = errno();
        r.push((
            "errno".into(),
            if fd < 0 && e == libc::ENOENT {
                Pass(format!("open of a missing file: errno {e}"))
            } else {
                Fail(format!("fd {fd}, errno {e}"))
            },
        ));

        // std's error texts come from libc.a's strerror_r (musl's table): FreeBSD numbers in?
        let texts: Vec<String> = [
            libc::ENOENT,
            libc::EAGAIN,
            libc::ECONNREFUSED,
            libc::ETIMEDOUT,
            libc::ENOSYS,
        ]
        .iter()
        .map(|&e| std::io::Error::from_raw_os_error(e).to_string())
        .collect();
        let ok = texts[0].contains("No such file")
            && texts[1].contains("emporarily")
            && texts[2].contains("efused")
            && texts[3].contains("imed out")
            && (texts[4].contains("not implemented") || texts[4].contains("Function"));
        r.push((
            "errno_text".into(),
            if ok {
                Pass(texts.join(" | "))
            } else {
                Fail(texts.join(" | "))
            },
        ));

        let mut fds = [0i32; 2];
        libc::pipe(fds.as_mut_ptr());
        let d = libc::fcntl(fds[0], libc::F_DUPFD_CLOEXEC, 0);
        let de = errno();
        let fdflags = if d >= 0 {
            libc::fcntl(d, libc::F_GETFD)
        } else {
            -1
        };
        r.push((
            "dupfd_cloexec".into(),
            if d >= 0 && fdflags & libc::FD_CLOEXEC != 0 {
                Pass(format!("fd {d}, FD_CLOEXEC set"))
            } else if cfg!(target_vendor = "sony") {
                Info(format!(
                    "fcntl(F_DUPFD_CLOEXEC) = {d}, errno {de}: the console duplicates no descriptor (dup EPERM, F_DUPFD EINVAL)"
                ))
            } else {
                Fail(format!(
                    "fcntl(F_DUPFD_CLOEXEC) = {d}, errno {de}, flags {fdflags}"
                ))
            },
        ));
        if d >= 0 {
            libc::close(d);
        }
        let p2 = libc::pipe2(fds.as_mut_ptr(), libc::O_CLOEXEC | libc::O_NONBLOCK);
        let fl = libc::fcntl(fds[0], libc::F_GETFL);
        r.push((
            "pipe2".into(),
            if p2 == 0 && fl & libc::O_NONBLOCK != 0 {
                Pass(format!("flags {fl:#x}"))
            } else {
                Fail(format!("rc {p2}, errno {}, flags {fl:#x}", errno()))
            },
        ));
        libc::close(fds[0]);
        libc::close(fds[1]);
    }
    #[cfg(all(target_os = "freebsd", target_vendor = "sony"))]
    unsafe {
        // What the kernel itself does with FreeBSD 10's socket type flags (the compat socket
        // takes them off; this asks the kernel directly).
        unsafe extern "C" {
            fn __sys_socketex(name: *const libc::c_char, domain: i32, ty: i32, proto: i32) -> i32;
        }
        let s = __sys_socketex(
            c"".as_ptr(),
            libc::AF_INET,
            libc::SOCK_DGRAM | libc::SOCK_NONBLOCK | libc::SOCK_CLOEXEC,
            0,
        );
        let e = errno();
        let fl = if s >= 0 {
            libc::fcntl(s, libc::F_GETFL)
        } else {
            -1
        };
        r.push((
            "kernel_sock_flags".into(),
            Info(format!(
                "socketex with SOCK_NONBLOCK|SOCK_CLOEXEC: fd {s}, errno {e}, O_NONBLOCK set: {}",
                fl >= 0 && fl & libc::O_NONBLOCK != 0
            )),
        ));
        if s >= 0 {
            libc::close(s);
        }
        let c = CString::new("/app0/eboot.bin").unwrap();
        let mut st: libc::stat = zeroed();
        let rc = libc::fstatat(libc::AT_FDCWD, c.as_ptr(), &mut st, 0);
        r.push((
            "fstatat".into(),
            Info(format!(
                "libc.a's fstatat: rc {rc}, errno {} (78 is ENOSYS: a musl stub)",
                errno()
            )),
        ));
    }
}

pub fn cases(cfg: &crate::Config) -> R {
    let mut r = Vec::new();
    stat_cases(cfg, &mut r);
    dirent_case(cfg, &mut r);
    sockname_case(&mut r);
    addrinfo_case(&mut r);
    kevent_case(&mut r);
    cmsg_case(&mut r);
    signal_cases(&mut r);
    misc_cases(&mut r);
    r
}
