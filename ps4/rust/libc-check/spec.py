"""What the libc check measures (ps4/rust/libc-check/check.sh): every type, field and constant
that the standard library and the game's system crates take from `libc` on the console.

Each entry names the C spelling (OpenOrbis headers) and the Rust spelling (the patched libc
crate, `target_os = "freebsd"`, `target_vendor = "sony"`). `who` says which code on the console
reads or writes it, and so which side is the truth when the two differ:

  kernel  a libkernel function (the FreeBSD 9 based kernel's ABI): the Rust side must have the
          FreeBSD layout; a different C value is the header's mistake (musl's Linux shape left
          in OpenOrbis' headers), and the console's own run is the last word.
  musl    a function of OpenOrbis' libc.a (musl, built with these headers): Rust must equal C.
  both    both sides are expected equal; a difference is a finding.

Known differences are listed in KNOWN with the reason; check.sh fails on any other.
"""

# (C type, Rust type, who, [(C field designator, Rust field path), ...])
STRUCTS = [
    ("struct stat", "stat", "kernel", [
        ("st_dev", "st_dev"), ("st_ino", "st_ino"), ("st_mode", "st_mode"),
        ("st_nlink", "st_nlink"), ("st_uid", "st_uid"), ("st_gid", "st_gid"),
        ("st_rdev", "st_rdev"), ("st_atim.tv_sec", "st_atime"),
        ("st_atim.tv_nsec", "st_atime_nsec"), ("st_mtim.tv_sec", "st_mtime"),
        ("st_mtim.tv_nsec", "st_mtime_nsec"), ("st_ctim.tv_sec", "st_ctime"),
        ("st_ctim.tv_nsec", "st_ctime_nsec"), ("st_size", "st_size"),
        ("st_blocks", "st_blocks"), ("st_blksize", "st_blksize"), ("st_flags", "st_flags"),
        ("st_gen", "st_gen"), ("st_birthtim.tv_sec", "st_birthtime"),
        ("st_birthtim.tv_nsec", "st_birthtime_nsec"),
    ]),
    # readdir is musl's, reading what the kernel's getdents writes.
    ("struct dirent", "dirent", "both", [
        ("d_fileno", "d_fileno"), ("d_reclen", "d_reclen"), ("d_type", "d_type"),
        ("d_namlen", "d_namlen"), ("d_name", "d_name"),
    ]),
    ("struct timespec", "timespec", "both", [("tv_sec", "tv_sec"), ("tv_nsec", "tv_nsec")]),
    ("struct timeval", "timeval", "both", [("tv_sec", "tv_sec"), ("tv_usec", "tv_usec")]),
    ("struct sockaddr", "sockaddr", "kernel", [
        ("sa_len", "sa_len"), ("sa_family", "sa_family"), ("sa_data", "sa_data"),
    ]),
    ("struct sockaddr_in", "sockaddr_in", "kernel", [
        ("sin_len", "sin_len"), ("sin_family", "sin_family"), ("sin_port", "sin_port"),
        ("sin_addr", "sin_addr"), ("sin_zero", "sin_zero"),
    ]),
    ("struct sockaddr_in6", "sockaddr_in6", "kernel", [
        ("sin6_len", "sin6_len"), ("sin6_family", "sin6_family"), ("sin6_port", "sin6_port"),
        ("sin6_flowinfo", "sin6_flowinfo"), ("sin6_addr", "sin6_addr"),
        ("sin6_scope_id", "sin6_scope_id"),
    ]),
    ("struct sockaddr_un", "sockaddr_un", "kernel", [
        ("sun_family", "sun_family"), ("sun_path", "sun_path"),
    ]),
    ("struct sockaddr_storage", "sockaddr_storage", "kernel", [("ss_family", "ss_family")]),
    ("struct in_addr", "in_addr", "both", [("s_addr", "s_addr")]),
    ("struct in6_addr", "in6_addr", "both", [("s6_addr", "s6_addr")]),
    ("struct ip_mreq", "ip_mreq", "kernel", [
        ("imr_multiaddr", "imr_multiaddr"), ("imr_interface", "imr_interface"),
    ]),
    ("struct ipv6_mreq", "ipv6_mreq", "kernel", [
        ("ipv6mr_multiaddr", "ipv6mr_multiaddr"), ("ipv6mr_interface", "ipv6mr_interface"),
    ]),
    ("struct in6_pktinfo", "in6_pktinfo", "kernel", [
        ("ipi6_addr", "ipi6_addr"), ("ipi6_ifindex", "ipi6_ifindex"),
    ]),
    ("struct linger", "linger", "kernel", [("l_onoff", "l_onoff"), ("l_linger", "l_linger")]),
    ("struct msghdr", "msghdr", "kernel", [
        ("msg_name", "msg_name"), ("msg_namelen", "msg_namelen"), ("msg_iov", "msg_iov"),
        ("msg_iovlen", "msg_iovlen"), ("msg_control", "msg_control"),
        ("msg_controllen", "msg_controllen"), ("msg_flags", "msg_flags"),
    ]),
    ("struct cmsghdr", "cmsghdr", "kernel", [
        ("cmsg_len", "cmsg_len"), ("cmsg_level", "cmsg_level"), ("cmsg_type", "cmsg_type"),
    ]),
    ("struct iovec", "iovec", "both", [("iov_base", "iov_base"), ("iov_len", "iov_len")]),
    ("struct pollfd", "pollfd", "kernel", [
        ("fd", "fd"), ("events", "events"), ("revents", "revents"),
    ]),
    ("struct kevent", "kevent", "kernel", [
        ("ident", "ident"), ("filter", "filter"), ("flags", "flags"), ("fflags", "fflags"),
        ("data", "data"), ("udata", "udata"),
    ]),
    # getaddrinfo, freeaddrinfo: musl.
    ("struct addrinfo", "addrinfo", "musl", [
        ("ai_flags", "ai_flags"), ("ai_family", "ai_family"), ("ai_socktype", "ai_socktype"),
        ("ai_protocol", "ai_protocol"), ("ai_addrlen", "ai_addrlen"),
        ("ai_addr", "ai_addr"), ("ai_canonname", "ai_canonname"), ("ai_next", "ai_next"),
    ]),
    # getpwuid_r: musl.
    ("struct passwd", "passwd", "musl", [
        ("pw_name", "pw_name"), ("pw_passwd", "pw_passwd"), ("pw_uid", "pw_uid"),
        ("pw_gid", "pw_gid"), ("pw_gecos", "pw_gecos"), ("pw_dir", "pw_dir"),
        ("pw_shell", "pw_shell"),
    ]),
    ("struct sigaction", "sigaction", "kernel", [
        ("sa_handler", "sa_sigaction"), ("sa_flags", "sa_flags"), ("sa_mask", "sa_mask"),
    ]),
    ("stack_t", "stack_t", "kernel", [
        ("ss_sp", "ss_sp"), ("ss_size", "ss_size"), ("ss_flags", "ss_flags"),
    ]),
    ("struct rlimit", "rlimit", "kernel", [("rlim_cur", "rlim_cur"), ("rlim_max", "rlim_max")]),
]

# (C type, Rust type, who): size and alignment only.
TYPES = [
    ("sigset_t", "sigset_t", "kernel"),
    ("pthread_t", "pthread_t", "kernel"),
    ("pthread_attr_t", "pthread_attr_t", "kernel"),
    ("pthread_mutex_t", "pthread_mutex_t", "kernel"),
    ("pthread_mutexattr_t", "pthread_mutexattr_t", "kernel"),
    ("pthread_cond_t", "pthread_cond_t", "kernel"),
    ("pthread_condattr_t", "pthread_condattr_t", "kernel"),
    ("pthread_rwlock_t", "pthread_rwlock_t", "kernel"),
    ("pthread_key_t", "pthread_key_t", "kernel"),
    ("off_t", "off_t", "both"), ("time_t", "time_t", "both"), ("size_t", "size_t", "both"),
    ("ssize_t", "ssize_t", "both"), ("socklen_t", "socklen_t", "both"),
    ("sa_family_t", "sa_family_t", "both"), ("in_port_t", "in_port_t", "both"),
    ("in_addr_t", "in_addr_t", "both"), ("mode_t", "mode_t", "kernel"),
    ("nlink_t", "nlink_t", "kernel"), ("ino_t", "ino_t", "kernel"), ("dev_t", "dev_t", "kernel"),
    ("uid_t", "uid_t", "both"), ("gid_t", "gid_t", "both"), ("pid_t", "pid_t", "both"),
    ("clockid_t", "clockid_t", "both"), ("nfds_t", "nfds_t", "kernel"),
    ("suseconds_t", "suseconds_t", "both"), ("blkcnt_t", "blkcnt_t", "both"),
    ("blksize_t", "blksize_t", "both"), ("long", "c_long", "both"),
    ("wchar_t", "wchar_t", "both"), ("rlim_t", "rlim_t", "kernel"),
]

# Constants: C name = Rust name unless given as (C, Rust). `who` for the group.
CONSTANTS = [
    ("both", [  # errno values: libkernel's and musl's (FreeBSD numbering in both)
        "EPERM", "ENOENT", "ESRCH", "EINTR", "EIO", "ENXIO", "E2BIG", "ENOEXEC", "EBADF",
        "ECHILD", "EDEADLK", "ENOMEM", "EACCES", "EFAULT", "EBUSY", "EEXIST", "EXDEV",
        "ENODEV", "ENOTDIR", "EISDIR", "EINVAL", "ENFILE", "EMFILE", "ENOTTY", "ETXTBSY",
        "EFBIG", "ENOSPC", "ESPIPE", "EROFS", "EMLINK", "EPIPE", "EDOM", "ERANGE", "EAGAIN",
        "EWOULDBLOCK", "EINPROGRESS", "EALREADY", "ENOTSOCK", "EDESTADDRREQ", "EMSGSIZE",
        "EPROTOTYPE", "ENOPROTOOPT", "EPROTONOSUPPORT", "EOPNOTSUPP", "ENOTSUP",
        "EAFNOSUPPORT", "EADDRINUSE", "EADDRNOTAVAIL", "ENETDOWN", "ENETUNREACH",
        "ENETRESET", "ECONNABORTED", "ECONNRESET", "ENOBUFS", "EISCONN", "ENOTCONN",
        "ETIMEDOUT", "ECONNREFUSED", "ELOOP", "ENAMETOOLONG", "EHOSTUNREACH", "ENOTEMPTY",
        "EDQUOT", "ESTALE", "ENOSYS", "EOVERFLOW", "ECANCELED", "EILSEQ", "ENOTRECOVERABLE",
        "EOWNERDEAD",
    ]),
    ("kernel", [  # open, fcntl: libkernel (see the link plan)
        "O_RDONLY", "O_WRONLY", "O_RDWR", "O_ACCMODE", "O_APPEND", "O_CREAT", "O_EXCL",
        "O_TRUNC", "O_NONBLOCK", "O_CLOEXEC", "O_DIRECTORY", "O_NOFOLLOW", "O_SYNC",
        "O_NOCTTY", "F_DUPFD", "F_GETFD", "F_SETFD", "F_GETFL", "F_SETFL", "F_GETLK",
        "F_SETLK", "F_SETLKW", "F_DUPFD_CLOEXEC", "FD_CLOEXEC", "AT_FDCWD",
        "AT_SYMLINK_NOFOLLOW", "AT_REMOVEDIR", "SEEK_SET", "SEEK_CUR", "SEEK_END",
    ]),
    ("both", [
        "S_IFMT", "S_IFREG", "S_IFDIR", "S_IFLNK", "S_IFIFO", "S_IFSOCK", "S_IFCHR", "S_IFBLK",
        "DT_UNKNOWN", "DT_FIFO", "DT_CHR", "DT_DIR", "DT_BLK", "DT_REG", "DT_LNK", "DT_SOCK",
    ]),
    ("kernel", [  # sockets: libkernel
        "AF_UNSPEC", "AF_UNIX", "AF_INET", "AF_INET6", "PF_INET", "PF_INET6",
        "SOCK_STREAM", "SOCK_DGRAM", "SOCK_RAW", "SOCK_SEQPACKET", "SOCK_CLOEXEC",
        "SOCK_NONBLOCK", "SOL_SOCKET", "SO_DEBUG", "SO_ACCEPTCONN", "SO_REUSEADDR",
        "SO_KEEPALIVE", "SO_DONTROUTE", "SO_BROADCAST", "SO_LINGER", "SO_OOBINLINE",
        "SO_REUSEPORT", "SO_TIMESTAMP", "SO_SNDBUF", "SO_RCVBUF", "SO_SNDLOWAT",
        "SO_RCVLOWAT", "SO_SNDTIMEO", "SO_RCVTIMEO", "SO_ERROR", "SO_TYPE", "SO_NOSIGPIPE",
        "IPPROTO_IP", "IPPROTO_ICMP", "IPPROTO_TCP", "IPPROTO_UDP", "IPPROTO_IPV6",
        "IPPROTO_ICMPV6", "IP_TOS", "IP_TTL", "IP_RECVDSTADDR", "IP_RECVTOS",
        "IP_MULTICAST_IF", "IP_MULTICAST_TTL", "IP_MULTICAST_LOOP", "IP_ADD_MEMBERSHIP",
        "IP_DROP_MEMBERSHIP", "IP_HDRINCL", "IPV6_UNICAST_HOPS", "IPV6_MULTICAST_IF",
        "IPV6_MULTICAST_HOPS", "IPV6_MULTICAST_LOOP", "IPV6_JOIN_GROUP", "IPV6_LEAVE_GROUP",
        "IPV6_V6ONLY", "IPV6_RECVPKTINFO", "IPV6_PKTINFO", "IPV6_RECVTCLASS", "IPV6_TCLASS",
        "IPV6_DONTFRAG", "TCP_NODELAY", "TCP_MAXSEG", "TCP_KEEPIDLE", "TCP_KEEPINTVL",
        "TCP_KEEPCNT", "MSG_OOB", "MSG_PEEK", "MSG_DONTROUTE", "MSG_EOR", "MSG_TRUNC",
        "MSG_CTRUNC", "MSG_WAITALL", "MSG_DONTWAIT", "MSG_NOSIGNAL", "MSG_CMSG_CLOEXEC",
        "SHUT_RD", "SHUT_WR", "SHUT_RDWR", "SCM_RIGHTS", "SOMAXCONN",
        "POLLIN", "POLLPRI", "POLLOUT", "POLLERR", "POLLHUP", "POLLNVAL",
        "POLLRDNORM", "POLLWRNORM",
    ]),
    ("musl", [  # getaddrinfo: musl
        "AI_PASSIVE", "AI_CANONNAME", "AI_NUMERICHOST", "AI_NUMERICSERV", "AI_ADDRCONFIG",
        "AI_V4MAPPED", "AI_ALL", "EAI_AGAIN", "EAI_BADFLAGS", "EAI_FAIL", "EAI_FAMILY",
        "EAI_MEMORY", "EAI_NONAME", "EAI_SERVICE", "EAI_SOCKTYPE", "EAI_SYSTEM",
        "EAI_OVERFLOW", "NI_NUMERICHOST", "NI_NUMERICSERV", "NI_NAMEREQD", "NI_DGRAM",
        "NI_MAXHOST",
    ]),
    ("kernel", [  # clocks, sleep: libkernel
        "CLOCK_REALTIME", "CLOCK_MONOTONIC", "CLOCK_PROCESS_CPUTIME_ID",
        "CLOCK_THREAD_CPUTIME_ID",
    ]),
    ("kernel", [  # pthread: libkernel
        "PTHREAD_STACK_MIN", "PTHREAD_CREATE_JOINABLE", "PTHREAD_CREATE_DETACHED",
        "PTHREAD_MUTEX_NORMAL", "PTHREAD_MUTEX_RECURSIVE", "PTHREAD_MUTEX_ERRORCHECK",
        "PTHREAD_MUTEX_DEFAULT",
    ]),
    ("kernel", [  # signals: libkernel's sigaction, sigaltstack, kill
        "SIGHUP", "SIGINT", "SIGQUIT", "SIGILL", "SIGTRAP", "SIGABRT", "SIGFPE", "SIGKILL",
        "SIGBUS", "SIGSEGV", "SIGSYS", "SIGPIPE", "SIGALRM", "SIGTERM", "SIGURG", "SIGSTOP",
        "SIGTSTP", "SIGCONT", "SIGCHLD", "SIGTTIN", "SIGTTOU", "SIGIO", "SIGXCPU", "SIGXFSZ",
        "SIGVTALRM", "SIGPROF", "SIGWINCH", "SIGUSR1", "SIGUSR2", "SA_ONSTACK", "SA_RESTART",
        "SA_RESETHAND", "SA_NODEFER", "SA_SIGINFO", "SA_NOCLDSTOP", "SIG_BLOCK",
        "SIG_UNBLOCK", "SIG_SETMASK", "SS_ONSTACK", "SS_DISABLE", "MINSIGSTKSZ", "SIGSTKSZ",
    ]),
    ("kernel", [  # mmap: libkernel
        "PROT_NONE", "PROT_READ", "PROT_WRITE", "PROT_EXEC", "MAP_SHARED", "MAP_PRIVATE",
        "MAP_FIXED", "MAP_ANON", "MAP_ANONYMOUS", "MAP_STACK", "MAP_NORESERVE",
        "MADV_NORMAL", "MADV_DONTNEED",
    ]),
    ("kernel", [  # sysconf, getrlimit: libkernel (see the link plan)
        "_SC_PAGESIZE", "_SC_NPROCESSORS_ONLN", "_SC_GETPW_R_SIZE_MAX", "_SC_CLK_TCK",
        "RLIMIT_NOFILE", "RLIMIT_STACK", "RLIM_INFINITY",
    ]),
]

# Known, explained differences: item as printed by check.sh -> reason. Each says which side is
# right on the console, why, and which self-test case checks it there (ps4/rust/selftest).
KNOWN = {}


def _known(items, reason):
    for i in items:
        KNOWN[i] = reason


HDR = "header has musl's (Linux) shape; the call is libkernel's, whose kernel is FreeBSD's: Rust right"
_known(["size struct stat"] + [f"offset struct stat.{f}" for f in (
    "st_nlink", "st_uid", "st_gid", "st_rdev", "st_atim.tv_sec", "st_atim.tv_nsec",
    "st_mtim.tv_sec", "st_mtim.tv_nsec", "st_ctim.tv_sec", "st_ctim.tv_nsec", "st_size",
    "st_blocks", "st_blksize", "st_flags", "st_gen", "st_birthtim.tv_sec", "st_birthtim.tv_nsec")]
    + ["size mode_t", "align mode_t"],
    "the header's mode_t is 32 bits (alltypes.h defines it twice, unsigned int first), FreeBSD's "
    "16; stat, fstat and lstat are libkernel's: Rust (FreeBSD 11 stat, 120 bytes) right; "
    "self-test abi.stat/fstat/lstat find the file size the kernel wrote at Rust's offset")
_known(["size struct sockaddr_un", "offset struct sockaddr_un.sun_family", "offset struct sockaddr_un.sun_path",
        "offset struct sockaddr_storage.ss_family"],
       HDR + " (no length byte in the header); self-test abi.getsockname reads sa_len and the family")
_known(["size struct msghdr", "offset struct msghdr.msg_flags", "size struct cmsghdr",
        "offset struct cmsghdr.cmsg_level", "offset struct cmsghdr.cmsg_type"],
       HDR + " (sendmsg, recvmsg); self-test abi.recvmsg_cmsg and abi.sendmsg_tos")
_known(["offset stack_t.ss_size", "offset stack_t.ss_flags", "const SS_DISABLE", "const SIGSTKSZ"],
       HDR + " (sigaltstack); self-test abi.sigaltstack shows the raw struct")
_known([f"{k} {t}" for t in ("pthread_attr_t", "pthread_mutex_t", "pthread_mutexattr_t", "pthread_cond_t",
                              "pthread_condattr_t", "pthread_rwlock_t") for k in ("size", "align")],
       "the header has musl's pthread objects; the console's pthreads are libkernel's (FreeBSD's: each "
       "type is a pointer to an object libkernel allocates): Rust right; every thread and lock case")
_known(["size nfds_t", "align nfds_t"],
       HDR + " (poll's count; passed in a register, and the kernel reads 32 bits); self-test abi.poll")
_known(["const F_DUPFD_CLOEXEC"],
       HDR + "; musl's own fcntl (not linked: libkernel's wins) knows only 1030; self-test "
       "abi.dupfd_cloexec and fs.try_clone ask the kernel for 17")
_known(["const AT_SYMLINK_NOFOLLOW", "const AT_REMOVEDIR"],
       HDR + "; the *at calls of libc.a that take them are musl stubs (ENOSYS), std's remove_dir_all "
       "does without them on the PS4 (patches/std/0003)")
_known(["const SOCK_CLOEXEC", "const SOCK_NONBLOCK"],
       "the header has Linux's values, which libc.a's socket strips; std, mio and socket2 pass "
       "FreeBSD's, which compat/ps4_compat.c's socket and accept4 take off and apply with fcntl: Rust "
       "right; self-test net_local.nonblocking, abi.kernel_sock_flags")
_known([f"const {c}" for c in (
    "IP_TOS", "IP_TTL", "IP_RECVTOS", "IP_MULTICAST_IF", "IP_MULTICAST_TTL", "IP_MULTICAST_LOOP",
    "IP_ADD_MEMBERSHIP", "IP_DROP_MEMBERSHIP", "IP_HDRINCL", "IPV6_UNICAST_HOPS", "IPV6_MULTICAST_IF",
    "IPV6_MULTICAST_HOPS", "IPV6_MULTICAST_LOOP", "IPV6_JOIN_GROUP", "IPV6_LEAVE_GROUP", "IPV6_V6ONLY",
    "IPV6_RECVPKTINFO", "IPV6_PKTINFO", "IPV6_RECVTCLASS", "IPV6_TCLASS", "TCP_KEEPIDLE",
    "TCP_KEEPINTVL", "TCP_KEEPCNT")],
    HDR + " (setsockopt, control messages); self-test abi.recvmsg_cmsg sets IP_RECVDSTADDR and "
    "IP_RECVTOS and sends IP_TOS")
_known([f"const MSG_{c}" for c in ("EOR", "TRUNC", "CTRUNC", "WAITALL", "DONTWAIT", "NOSIGNAL", "CMSG_CLOEXEC")]
       + ["const POLLWRNORM"], HDR + " (send/recv flags, poll); the net cases")
_known(["const CLOCK_MONOTONIC", "const CLOCK_PROCESS_CPUTIME_ID", "const CLOCK_THREAD_CPUTIME_ID"],
       HDR + " (clock_gettime); self-test time.sleep_100ms (std's Instant) and time.resolution")
_known([f"const SIG{c}" for c in ("BUS", "SYS", "URG", "STOP", "TSTP", "CONT", "CHLD", "IO", "USR1", "USR2")]
       + [f"const SA_{c}" for c in ("ONSTACK", "RESTART", "RESETHAND", "NODEFER", "SIGINFO", "NOCLDSTOP")]
       + ["const SIG_BLOCK", "const SIG_UNBLOCK", "const SIG_SETMASK"],
       HDR + " (sigaction, sigprocmask, raise, kill take FreeBSD's signal numbers and flags); "
       "self-test abi.sigaction")
_known(["const _SC_PAGESIZE", "const _SC_NPROCESSORS_ONLN", "const _SC_GETPW_R_SIZE_MAX", "const _SC_CLK_TCK"],
       "musl's sysconf numbering in the header; the link takes libkernel's sysconf (FreeBSD numbering, "
       "link.sh puts libkernel first): Rust right; self-test abi.pagesize compares it with getpagesize")
_known(["const RLIMIT_NOFILE", "const RLIM_INFINITY"], HDR + " (getrlimit)")
_known(["size wchar_t", "align wchar_t"],
       "the header's C wchar_t is 16 bits, FreeBSD's (and Rust's) 32; no Rust code passes a wchar_t "
       "to libc.a (std has none), so nothing reads it: open, harmless")
