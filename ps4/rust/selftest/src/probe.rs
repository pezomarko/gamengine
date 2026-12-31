//! Questions console run 1 left open, asked several ways at once so that one run answers them:
//! where TCP to the LAN is refused (EACCES in run 1: which socket call, which destination), why
//! name lookups get EACCES (is it port 53?), and which control messages the kernel takes on
//! sendmsg (run 1: ENOPROTOOPT for a 4-byte IP_TOS). Every line is INFO: facts for the notes;
//! the verdicts are in the other cases.

use crate::{Config, Info, Outcome};
use std::mem::{size_of, zeroed};
use std::time::{Duration, Instant};

type R = Vec<(String, Outcome)>;

fn errno() -> i32 {
    std::io::Error::last_os_error().raw_os_error().unwrap_or(-1)
}

fn sin(ip: [u8; 4], port: u16) -> libc::sockaddr_in {
    let mut a: libc::sockaddr_in = unsafe { zeroed() };
    #[cfg(target_os = "freebsd")]
    {
        a.sin_len = 16;
    }
    a.sin_family = libc::AF_INET as _;
    a.sin_port = port.to_be();
    a.sin_addr.s_addr = u32::from_ne_bytes(ip);
    a
}

fn parse_ip(s: &str) -> [u8; 4] {
    s.parse::<std::net::Ipv4Addr>()
        .map(|a| a.octets())
        .unwrap_or([0, 0, 0, 0])
}

#[cfg(all(target_os = "freebsd", target_vendor = "sony"))]
unsafe extern "C" {
    fn __sys_socketex(name: *const libc::c_char, domain: i32, ty: i32, proto: i32) -> i32;
    fn _connect(s: i32, addr: *const libc::sockaddr, len: libc::socklen_t) -> i32;
    fn _sendmsg(s: i32, m: *const libc::msghdr, flags: i32) -> isize;
    fn gm_ps4_sendmsg_dropped(i: i32, level: *mut i32, ty: *mut i32) -> i32;
    fn gm_ps4_scenet_tcp(ip_be: u32, port_be: u16, step: *mut i32) -> i32;
    fn gm_ps4_scenet_resolve(name: *const libc::c_char, addr: *mut u32) -> i32;
}

#[cfg(all(target_os = "freebsd", target_vendor = "sony"))]
fn dns_probes(r: &mut R) {
    for name in [c"example.com", c"github.com"] {
        let mut a = 0u32;
        let t = Instant::now();
        let rc = unsafe { gm_ps4_scenet_resolve(name.as_ptr(), &mut a) };
        r.push((
            format!("dns.scenet_{}", name.to_str().unwrap().replace('.', "_")),
            Info(format!(
                "libSceNet's resolver: {rc:#x}, address {:?}, in {:?}",
                a.to_ne_bytes(),
                t.elapsed()
            )),
        ));
    }
}

/// A non-blocking connect, waited for up to 3 s with poll; what came of it.
fn connect_wait(s: i32, a: &libc::sockaddr_in, raw: bool) -> String {
    unsafe {
        let fl = libc::fcntl(s, libc::F_GETFL);
        libc::fcntl(s, libc::F_SETFL, fl | libc::O_NONBLOCK);
        let p = a as *const libc::sockaddr_in as *const libc::sockaddr;
        #[cfg(all(target_os = "freebsd", target_vendor = "sony"))]
        let rc = if raw {
            _connect(s, p, 16)
        } else {
            libc::connect(s, p, 16)
        };
        #[cfg(not(all(target_os = "freebsd", target_vendor = "sony")))]
        let rc = {
            let _ = raw;
            libc::connect(s, p, size_of::<libc::sockaddr_in>() as u32)
        };
        let e = errno();
        if rc == 0 {
            return "connected at once".into();
        }
        if e != libc::EINPROGRESS {
            return format!("connect: errno {e}");
        }
        let t = Instant::now();
        let mut pf = libc::pollfd {
            fd: s,
            events: libc::POLLOUT,
            revents: 0,
        };
        let n = libc::poll(&mut pf, 1, 3000);
        let mut so: libc::c_int = 0;
        let mut len = 4;
        libc::getsockopt(
            s,
            libc::SOL_SOCKET,
            libc::SO_ERROR,
            &mut so as *mut _ as *mut _,
            &mut len,
        );
        match (n, so) {
            (0, _) => format!("EINPROGRESS, then nothing in 3 s"),
            (_, 0) => format!("connected after {:?}", t.elapsed()),
            (_, so) => format!("EINPROGRESS, then SO_ERROR {so} after {:?}", t.elapsed()),
        }
    }
}

fn tcp_probes(cfg: &Config, r: &mut R) {
    let pc = parse_ip(&cfg.server);
    let targets = [
        ("pc_echo", pc, cfg.tcp_port),
        ("pc_4433", pc, 4433),
        ("pc_80", pc, 80),
        ("pc_443", pc, 443),
        ("router_80", [192, 168, 1, 1], 80),
        ("internet_80", [1, 1, 1, 1], 80),
    ];
    for (name, ip, port) in targets {
        let a = sin(ip, port);
        let s = unsafe { libc::socket(libc::AF_INET, libc::SOCK_STREAM, 0) };
        let out = if s < 0 {
            format!("socket: errno {}", errno())
        } else {
            connect_wait(s, &a, false)
        };
        if s >= 0 {
            unsafe { libc::close(s) };
        }
        r.push((
            format!("tcp.{name}"),
            Info(format!("socket + connect to {ip:?}:{port}: {out}")),
        ));
    }
    #[cfg(all(target_os = "freebsd", target_vendor = "sony"))]
    unsafe {
        let a = sin(pc, cfg.tcp_port);
        let s = __sys_socketex(c"gm-tcp".as_ptr(), libc::AF_INET, libc::SOCK_STREAM, 0);
        let out = if s < 0 {
            format!("socketex: errno {}", errno())
        } else {
            connect_wait(s, &a, false)
        };
        if s >= 0 {
            libc::close(s);
        }
        r.push((
            "tcp.named_socketex".into(),
            Info(format!("socketex(\"gm-tcp\") + connect to the PC: {out}")),
        ));
        let s = libc::socket(libc::AF_INET, libc::SOCK_STREAM, 0);
        let out = if s < 0 {
            format!("socket: errno {}", errno())
        } else {
            connect_wait(s, &a, true)
        };
        if s >= 0 {
            libc::close(s);
        }
        r.push((
            "tcp.underscore_connect".into(),
            Info(format!("socket + _connect to the PC: {out}")),
        ));
    }
    #[cfg(all(target_os = "freebsd", target_vendor = "sony"))]
    unsafe {
        let mut step = 0;
        let t = Instant::now();
        let rc = gm_ps4_scenet_tcp(u32::from_ne_bytes(pc), cfg.tcp_port.to_be(), &mut step);
        r.push(("tcp.scenet".into(), Info(format!("libSceNet's sceNetSocket + sceNetConnect to the PC: {rc:#x} at step {step} (4 = connect) after {:?}", t.elapsed()))));
    }
    let t = Instant::now();
    let res = std::net::TcpStream::connect_timeout(
        &std::net::SocketAddr::from((pc, cfg.tcp_port)),
        Duration::from_secs(3),
    );
    r.push((
        "tcp.std_connect_timeout".into(),
        Info(format!(
            "{:?} after {:?}",
            res.map(|s| s.local_addr()),
            t.elapsed()
        )),
    ));
}

fn udp_port_probes(cfg: &Config, r: &mut R) {
    let pc = parse_ip(&cfg.server);
    for (name, ip, port) in [
        ("pc_echo", pc, cfg.udp_port),
        ("pc_53", pc, 53),
        ("router_53", [192, 168, 1, 1], 53),
        ("internet_53", [1, 1, 1, 1], 53),
        ("pc_1000", pc, 1000),
    ] {
        let a = sin(ip, port);
        let s = unsafe { libc::socket(libc::AF_INET, libc::SOCK_DGRAM, 0) };
        let n = unsafe {
            libc::sendto(
                s,
                b"probe".as_ptr().cast(),
                5,
                0,
                &a as *const _ as *const libc::sockaddr,
                16,
            )
        };
        let e = errno();
        unsafe { libc::close(s) };
        r.push((
            format!("udp.{name}"),
            Info(format!(
                "sendto {ip:?}:{port}: {n} (errno {})",
                if n < 0 { e } else { 0 }
            )),
        ));
    }
}

#[cfg(all(target_os = "freebsd", target_vendor = "sony"))]
fn cmsg_probes(r: &mut R) {
    unsafe {
        let rx = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        let tx = libc::socket(libc::AF_INET, libc::SOCK_DGRAM, 0);
        let any = sin([0, 0, 0, 0], 0);
        libc::bind(tx, &any as *const _ as *const libc::sockaddr, 16);
        let mut dst = sin([127, 0, 0, 1], rx.local_addr().unwrap().port());
        let mut try_one = |level: i32, ty: i32, data: &[u8]| -> String {
            let mut payload = *b"cmsg";
            let mut iov = libc::iovec {
                iov_base: payload.as_mut_ptr().cast(),
                iov_len: 4,
            };
            let mut ctl = [0u64; 8];
            let mut m: libc::msghdr = zeroed();
            m.msg_name = &mut dst as *mut _ as *mut _;
            m.msg_namelen = 16;
            m.msg_iov = &mut iov;
            m.msg_iovlen = 1;
            m.msg_control = ctl.as_mut_ptr().cast();
            m.msg_controllen = libc::CMSG_SPACE(data.len() as u32) as _;
            let c = libc::CMSG_FIRSTHDR(&m);
            (*c).cmsg_level = level;
            (*c).cmsg_type = ty;
            (*c).cmsg_len = libc::CMSG_LEN(data.len() as u32) as _;
            std::ptr::copy_nonoverlapping(data.as_ptr(), libc::CMSG_DATA(c), data.len());
            let n = _sendmsg(tx, &m, 0);
            if n < 0 {
                format!("errno {}", errno())
            } else {
                format!("sent {n}")
            }
        };
        r.push((
            "cmsg.ip_tos_int".into(),
            Info(format!(
                "_sendmsg with IP_TOS as an int: {}",
                try_one(libc::IPPROTO_IP, libc::IP_TOS, &2i32.to_ne_bytes())
            )),
        ));
        r.push((
            "cmsg.ip_tos_byte".into(),
            Info(format!(
                "_sendmsg with IP_TOS as a byte (quinn-udp's): {}",
                try_one(libc::IPPROTO_IP, libc::IP_TOS, &[2u8])
            )),
        ));
        r.push((
            "cmsg.ip_sendsrcaddr".into(),
            Info(format!(
                "_sendmsg with IP_SENDSRCADDR 127.0.0.1: {}",
                try_one(libc::IPPROTO_IP, libc::IP_SENDSRCADDR, &[127, 0, 0, 1])
            )),
        ));
        libc::close(tx);
        let mut dropped = Vec::new();
        for i in 0..8 {
            let (mut l, mut t) = (0, 0);
            if gm_ps4_sendmsg_dropped(i, &mut l, &mut t) == 0 {
                break;
            }
            dropped.push(format!("({l},{t})"));
        }
        r.push((
            "cmsg.compat_dropped".into(),
            Info(format!(
                "control messages compat's sendmsg leaves out so far: {}",
                if dropped.is_empty() {
                    "none".into()
                } else {
                    dropped.join(" ")
                }
            )),
        ));
    }
}

/// How a socket becomes non-blocking on the console (run 2: std's connect_timeout, which sets
/// FIONBIO and connects, got EACCES at once, while a socket with O_NONBLOCK by fcntl connected
/// "at once", as a blocking one would). Each recv waits at most 1 s (SO_RCVTIMEO), so a blocking
/// socket shows as a 1 s wait instead of a hang.
fn nonblocking_probes(cfg: &Config, r: &mut R) {
    let pc = parse_ip(&cfg.server);
    let a = sin(pc, cfg.tcp_port);
    unsafe {
        let tv = libc::timeval {
            tv_sec: 1,
            tv_usec: 0,
        };
        let guard = |s: i32| {
            libc::setsockopt(
                s,
                libc::SOL_SOCKET,
                libc::SO_RCVTIMEO,
                &tv as *const _ as *const _,
                size_of_timeval(),
            );
        };
        let recv_wait = |s: i32| -> String {
            let mut b = [0u8; 8];
            let t = Instant::now();
            let n = libc::recv(s, b.as_mut_ptr().cast(), 8, 0);
            let e = errno();
            format!(
                "recv {n} (errno {}) after {:?}",
                if n < 0 { e } else { 0 },
                t.elapsed()
            )
        };
        // 1. FIONBIO, then connect.
        let s = libc::socket(libc::AF_INET, libc::SOCK_STREAM, 0);
        let mut one: libc::c_int = 1;
        let io = libc::ioctl(s, libc::FIONBIO, &mut one);
        let ioe = errno();
        let c = raw_connect(s, &a);
        let ce = errno();
        let mut after = String::new();
        if c < 0 && ce == libc::EINPROGRESS {
            let mut pf = libc::pollfd {
                fd: s,
                events: libc::POLLOUT,
                revents: 0,
            };
            let n = libc::poll(&mut pf, 1, 3000);
            let mut so: libc::c_int = 0;
            let mut len = 4;
            libc::getsockopt(
                s,
                libc::SOL_SOCKET,
                libc::SO_ERROR,
                &mut so as *mut _ as *mut _,
                &mut len,
            );
            after = format!(", poll {n} revents {:#x}, SO_ERROR {so}", pf.revents);
        }
        libc::close(s);
        r.push((
            "nb.fionbio_connect".into(),
            Info(format!(
                "ioctl(FIONBIO) {io} (errno {}), connect {c} (errno {}){after}",
                if io < 0 { ioe } else { 0 },
                if c < 0 { ce } else { 0 }
            )),
        ));
        // 2. O_NONBLOCK by fcntl before connect; then recv with nothing sent.
        let s = libc::socket(libc::AF_INET, libc::SOCK_STREAM, 0);
        guard(s);
        let fl = libc::fcntl(s, libc::F_GETFL);
        let sf = libc::fcntl(s, libc::F_SETFL, fl | libc::O_NONBLOCK);
        let fl2 = libc::fcntl(s, libc::F_GETFL);
        let t = Instant::now();
        let c = raw_connect(s, &a);
        let ce = errno();
        let ct = t.elapsed();
        let rw = if c == 0 {
            recv_wait(s)
        } else {
            "not connected".into()
        };
        libc::close(s);
        r.push(("nb.fcntl_tcp".into(), Info(format!("F_SETFL O_NONBLOCK {sf}, flags {fl:#x} -> {fl2:#x}; connect {c} (errno {}) in {ct:?}; {rw}", if c < 0 { ce } else { 0 }))));
        // 3. A blocking connect, then FIONBIO, then recv with nothing sent.
        let s = libc::socket(libc::AF_INET, libc::SOCK_STREAM, 0);
        guard(s);
        let c = raw_connect(s, &a);
        let mut one: libc::c_int = 1;
        let io = if c == 0 {
            libc::ioctl(s, libc::FIONBIO, &mut one)
        } else {
            -2
        };
        let ioe = errno();
        let rw = if c == 0 {
            recv_wait(s)
        } else {
            "not connected".into()
        };
        libc::close(s);
        r.push((
            "nb.connected_fionbio".into(),
            Info(format!(
                "blocking connect {c}; then ioctl(FIONBIO) {io} (errno {}); {rw}",
                if io < 0 { ioe } else { 0 }
            )),
        ));
        // 4. UDP: O_NONBLOCK by fcntl, then FIONBIO, each followed by a recv with nothing sent.
        let s = libc::socket(libc::AF_INET, libc::SOCK_DGRAM, 0);
        guard(s);
        let any = sin([0, 0, 0, 0], 0);
        libc::bind(s, &any as *const _ as *const libc::sockaddr, 16);
        let fl = libc::fcntl(s, libc::F_GETFL);
        libc::fcntl(s, libc::F_SETFL, fl | libc::O_NONBLOCK);
        let rw1 = recv_wait(s);
        let mut one: libc::c_int = 1;
        let io = libc::ioctl(s, libc::FIONBIO, &mut one);
        let rw2 = recv_wait(s);
        libc::close(s);
        // 6. libSceNet's own option SO_NBIO (0x1200), on a connected TCP socket and on a UDP
        // socket, each followed by a recv with nothing sent.
        let one: libc::c_int = 1;
        let s = libc::socket(libc::AF_INET, libc::SOCK_STREAM, 0);
        guard(s);
        let c = raw_connect(s, &a);
        let so = libc::setsockopt(s, libc::SOL_SOCKET, 0x1200, &one as *const _ as *const _, 4);
        let soe = errno();
        let rw = if c == 0 {
            recv_wait(s)
        } else {
            "not connected".into()
        };
        libc::close(s);
        r.push((
            "nb.so_nbio_tcp".into(),
            Info(format!(
                "connect {c}; setsockopt(SO_NBIO) {so} (errno {}); {rw}",
                if so < 0 { soe } else { 0 }
            )),
        ));
        let s = libc::socket(libc::AF_INET, libc::SOCK_DGRAM, 0);
        guard(s);
        let any = sin([0, 0, 0, 0], 0);
        libc::bind(s, &any as *const _ as *const libc::sockaddr, 16);
        let so = libc::setsockopt(s, libc::SOL_SOCKET, 0x1200, &one as *const _ as *const _, 4);
        let soe = errno();
        let rw = recv_wait(s);
        libc::close(s);
        r.push((
            "nb.so_nbio_udp".into(),
            Info(format!(
                "setsockopt(SO_NBIO) {so} (errno {}); {rw}",
                if so < 0 { soe } else { 0 }
            )),
        ));
        // 7. compat's SOCK_NONBLOCK (what mio does), connected, then recv with nothing sent.
        let s = libc::socket(libc::AF_INET, libc::SOCK_STREAM | libc::SOCK_NONBLOCK, 0);
        let se = errno();
        let mut rw = format!("socket {s} (errno {se})");
        if s >= 0 {
            guard(s);
            let c = libc::connect(
                s,
                &a as *const _ as *const libc::sockaddr,
                size_of::<libc::sockaddr_in>() as u32,
            );
            let ce = errno();
            let mut pf = libc::pollfd {
                fd: s,
                events: libc::POLLOUT,
                revents: 0,
            };
            let n = libc::poll(&mut pf, 1, 3000);
            rw = format!(
                "connect {c} (errno {}), poll {n} revents {:#x}; {}",
                if c < 0 { ce } else { 0 },
                pf.revents,
                recv_wait(s)
            );
            libc::close(s);
        }
        #[cfg(all(target_os = "freebsd", target_vendor = "sony"))]
        let how = {
            unsafe extern "C" {
                fn gm_ps4_nonblocking_how(i: i32) -> i32;
            }
            format!(
                " (compat made sockets non-blocking by FIONBIO {}, SO_NBIO {}, fcntl {} times)",
                gm_ps4_nonblocking_how(1),
                gm_ps4_nonblocking_how(2),
                gm_ps4_nonblocking_how(3)
            )
        };
        #[cfg(not(all(target_os = "freebsd", target_vendor = "sony")))]
        let how = String::new();
        r.push((
            "nb.compat_tcp".into(),
            Info(format!("socket(SOCK_NONBLOCK): {rw}{how}")),
        ));
        // 8. MSG_DONTWAIT per call on blocking sockets (a way round sockets that stay blocking):
        // a connected TCP socket and a bound UDP socket, recv with nothing sent.
        let dontwait = |s: i32| -> String {
            let mut b = [0u8; 8];
            let t = Instant::now();
            let n = libc::recv(s, b.as_mut_ptr().cast(), 8, libc::MSG_DONTWAIT);
            let e = errno();
            format!(
                "recv(MSG_DONTWAIT) {n} (errno {}) after {:?}",
                if n < 0 { e } else { 0 },
                t.elapsed()
            )
        };
        let s = libc::socket(libc::AF_INET, libc::SOCK_STREAM, 0);
        guard(s);
        let c = raw_connect(s, &a);
        let rw = if c == 0 {
            dontwait(s)
        } else {
            "not connected".into()
        };
        libc::close(s);
        r.push(("nb.dontwait_tcp".into(), Info(format!("connect {c}; {rw}"))));
        let s = libc::socket(libc::AF_INET, libc::SOCK_DGRAM, 0);
        guard(s);
        let any = sin([0, 0, 0, 0], 0);
        libc::bind(s, &any as *const _ as *const libc::sockaddr, 16);
        let rw = dontwait(s);
        libc::close(s);
        r.push(("nb.dontwait_udp".into(), Info(rw)));
        // 5. compat's connect on a non-blocking socket (what mio and socket2 do).
        let s = libc::socket(libc::AF_INET, libc::SOCK_STREAM | libc::SOCK_NONBLOCK, 0);
        let c = libc::connect(
            s,
            &a as *const _ as *const libc::sockaddr,
            size_of::<libc::sockaddr_in>() as u32,
        );
        let ce = errno();
        libc::close(s);
        r.push((
            "nb.compat_connect".into(),
            Info(format!(
                "socket(SOCK_NONBLOCK) + connect through compat: {c} (errno {})",
                if c < 0 { ce } else { 0 }
            )),
        ));
        r.push((
            "nb.udp".into(),
            Info(format!(
                "after fcntl O_NONBLOCK: {rw1}; after ioctl(FIONBIO) {io}: {rw2}"
            )),
        ));
    }
}

/// The kernel's own connect (libkernel's _connect on the PS4: compat's connect retries an EACCES
/// on a non-blocking socket, and these probes ask what the kernel itself says).
unsafe fn raw_connect(s: i32, a: &libc::sockaddr_in) -> i32 {
    let p = a as *const libc::sockaddr_in as *const libc::sockaddr;
    #[cfg(all(target_os = "freebsd", target_vendor = "sony"))]
    return unsafe { _connect(s, p, 16) };
    #[cfg(not(all(target_os = "freebsd", target_vendor = "sony")))]
    return unsafe { libc::connect(s, p, std::mem::size_of::<libc::sockaddr_in>() as u32) };
}

fn size_of_timeval() -> libc::socklen_t {
    std::mem::size_of::<libc::timeval>() as libc::socklen_t
}

pub fn cases(cfg: &Config) -> R {
    let mut r = Vec::new();
    nonblocking_probes(cfg, &mut r);
    tcp_probes(cfg, &mut r);
    udp_port_probes(cfg, &mut r);
    #[cfg(all(target_os = "freebsd", target_vendor = "sony"))]
    cmsg_probes(&mut r);
    #[cfg(all(target_os = "freebsd", target_vendor = "sony"))]
    dns_probes(&mut r);
    r
}
