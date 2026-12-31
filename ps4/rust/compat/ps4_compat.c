// FreeBSD functions that Rust's standard library and the game's crates call on the PS4, where
// the console's libraries lack them or have a stub (ps4/rust/README.md, "The link"). Rust sees
// the console as FreeBSD (target_os "freebsd", target_vendor "sony"), so crates call what
// FreeBSD has; this file is linked into every Rust program for the console, before libkernel
// and libc.a, so these definitions win over the stubs. Nothing here is used on other targets.
//
// Built with the OpenOrbis headers, whose values are partly musl's (Linux) and partly FreeBSD's:
// every constant this file needs is written out with its FreeBSD value instead, because what
// it talks to is the FreeBSD-based kernel through libkernel.
#include <stddef.h>
#include <stdint.h>

typedef unsigned int gm_socklen_t;
struct sockaddr;
struct timespec_fbsd {
    int64_t tv_sec;
    long tv_nsec;
};

// libkernel (system calls with FreeBSD numbering).
extern int *__error(void);
extern int sysctl(const int *name, unsigned namelen, void *old, size_t *oldlen, const void *new_,
                  size_t newlen);
extern int open(const char *path, int flags, ...);
extern long read(int fd, void *buf, size_t n);
extern int close(int fd);
extern int fcntl(int fd, int cmd, ...);
extern int accept(int s, struct sockaddr *addr, gm_socklen_t *len);
extern int __sys_socketex(const char *name, int domain, int type, int protocol);
extern int pthread_set_name_np(void *thread, const char *name);
extern int clock_gettime(int clock, struct timespec_fbsd *ts);
extern int nanosleep(const struct timespec_fbsd *req, struct timespec_fbsd *rem);
extern int sceKernelDebugOutText(int channel, const char *text, ...);
extern void abort(void);

#define FBSD_EINTR 4
#define FBSD_EIO 5
#define FBSD_EINVAL 22
#define FBSD_F_SETFD 2
#define FBSD_F_GETFL 3
#define FBSD_F_SETFL 4
#define FBSD_FD_CLOEXEC 1
#define FBSD_O_RDONLY 0
#define FBSD_O_NONBLOCK 0x0004
#define FBSD_O_CLOEXEC 0x00100000
#define FBSD_SOCK_CLOEXEC 0x10000000
#define FBSD_SOCK_NONBLOCK 0x20000000
#define FBSD_CTL_KERN 1
#define FBSD_KERN_ARND 37
#define FBSD_TIMER_ABSTIME 1

// Which random source worked first: 0 none yet, 1 sysctl kern.arandom, 2 /dev/urandom.
// The self-test reads it (gm_ps4_random_source) to report what the console has.
static volatile int random_source;

int gm_ps4_random_source(void) { return random_source; }

static int arandom(unsigned char *buf, size_t n) {
    int mib[2] = {FBSD_CTL_KERN, FBSD_KERN_ARND};
    while (n > 0) {
        size_t len = n > 256 ? 256 : n;
        if (sysctl(mib, 2, buf, &len, NULL, 0) != 0 || len == 0) return -1;
        buf += len;
        n -= len;
    }
    return 0;
}

static int urandom(unsigned char *buf, size_t n) {
    int fd = open("/dev/urandom", FBSD_O_RDONLY | FBSD_O_CLOEXEC);
    if (fd < 0) return -1;
    while (n > 0) {
        long got = read(fd, buf, n);
        if (got < 0 && *__error() == FBSD_EINTR) continue;
        if (got <= 0) {
            close(fd);
            return -1;
        }
        buf += got;
        n -= (size_t)got;
    }
    close(fd);
    return 0;
}

extern int sceKernelLoadStartModule(const char *path, size_t argc, const void *argv, uint32_t flags,
                                    void *opt, int *res);
extern int sceKernelDlsym(int handle, const char *symbol, void **addr);
extern const char *sceKernelGetFsSandboxRandomWord(void);

// A system module by name, from the sandbox's view of /system/common/lib; its handle or < 0.
static int load_system_module(const char *file) {
    char path[128] = "/";
    size_t n = 1;
    const char *word = sceKernelGetFsSandboxRandomWord();
    for (size_t i = 0; word && word[i] && n < 40; i++) path[n++] = word[i];
    const char *mid = "/common/lib/";
    for (size_t i = 0; mid[i]; i++) path[n++] = mid[i];
    for (size_t i = 0; file[i] && n < sizeof path - 1; i++) path[n++] = file[i];
    path[n] = 0;
    int h = sceKernelLoadStartModule(path, 0, NULL, 0, NULL, NULL);
    if (h < 0) h = sceKernelLoadStartModule(file, 0, NULL, 0, NULL, NULL);
    return h;
}

// The third source: libSceRandom's sceRandomGetRandomNumber (at most 64 bytes a call), loaded
// on first use only, so that no program depends on the module to start.
static int (*sce_random)(void *buf, size_t n);

static int scerandom(unsigned char *buf, size_t n) {
    if (!sce_random) {
        int h = load_system_module("libSceRandom.sprx");
        void *fn = NULL;
        if (h < 0 || sceKernelDlsym(h, "sceRandomGetRandomNumber", &fn) != 0 || !fn) return -1;
        sce_random = (int (*)(void *, size_t))fn;
    }
    while (n > 0) {
        size_t len = n > 64 ? 64 : n;
        if (sce_random(buf, len) != 0) return -1;
        buf += len;
        n -= len;
    }
    return 0;
}

// FreeBSD's arc4random_buf never fails. With no source of randomness the program cannot
// keep that promise (hash map seeds, TLS keys), so it says so in the log and stops.
void arc4random_buf(void *buf, size_t n) {
    int src = random_source;
    if ((src == 0 || src == 1) && arandom(buf, n) == 0) {
        random_source = 1;
        return;
    }
    if ((src == 0 || src == 2) && urandom(buf, n) == 0) {
        random_source = 2;
        return;
    }
    if (scerandom(buf, n) == 0) {
        random_source = 3;
        return;
    }
    sceKernelDebugOutText(0, "[gm-ps4] arc4random_buf: no source works (kern.arandom, /dev/urandom, libSceRandom)\n");
    abort();
}

uint32_t arc4random(void) {
    uint32_t v;
    arc4random_buf(&v, sizeof v);
    return v;
}

// libc.a's getrandom and getentropy are musl stubs returning ENOSYS; the getrandom crate
// (FreeBSD 12+ path) calls getrandom.
long getrandom(void *buf, size_t n, unsigned flags) {
    (void)flags;
    arc4random_buf(buf, n);
    return (long)n;
}

int getentropy(void *buf, size_t n) {
    if (n > 256) {
        *__error() = FBSD_EIO;
        return -1;
    }
    arc4random_buf(buf, n);
    return 0;
}

// FreeBSD 12.2+ spelling; libkernel has the older pthread_set_name_np.
int pthread_setname_np(void *thread, const char *name) {
    pthread_set_name_np(thread, name);
    return 0;
}

extern int ioctl(int fd, unsigned long req, ...);
#define FBSD_FIONBIO 0x8004667eUL

// Non-blocking by FIONBIO as well as by O_NONBLOCK: console run 2 showed a socket with
// O_NONBLOCK from fcntl still connecting as a blocking one would; FIONBIO made UDP sockets
// non-blocking in run 1 (std's set_nonblocking).
static int apply_flags(int fd, int flags) {
    if (flags & FBSD_SOCK_CLOEXEC) fcntl(fd, FBSD_F_SETFD, FBSD_FD_CLOEXEC);
    if (flags & FBSD_SOCK_NONBLOCK) {
        int one = 1;
        int fl = fcntl(fd, FBSD_F_GETFL);
        if (fl < 0 || fcntl(fd, FBSD_F_SETFL, fl | FBSD_O_NONBLOCK) < 0 || ioctl(fd, FBSD_FIONBIO, &one) < 0) {
            int e = *__error();
            close(fd);
            *__error() = e;
            return -1;
        }
    }
    return fd;
}

// The type flags SOCK_CLOEXEC and SOCK_NONBLOCK came with FreeBSD 10; the console's kernel
// is FreeBSD 9 based (console run 1: socketex with them gave EPROTONOSUPPORT). std, mio and
// socket2 pass FreeBSD's values; libc.a's own code (musl's resolver, getaddrinfo) passes
// Linux's (0x80000, 0x800), because this definition replaces libc.a's socket for it too. Both
// sets are taken off the type (no socket type uses those bits) and applied with fcntl, always
// (the same on every firmware, whether or not its kernel knows them).
#define LINUX_SOCK_CLOEXEC 0x80000
#define LINUX_SOCK_NONBLOCK 0x800

int socket(int domain, int type, int protocol) {
    int flags = type & (FBSD_SOCK_CLOEXEC | FBSD_SOCK_NONBLOCK);
    if (type & LINUX_SOCK_CLOEXEC) flags |= FBSD_SOCK_CLOEXEC;
    if (type & LINUX_SOCK_NONBLOCK) flags |= FBSD_SOCK_NONBLOCK;
    type &= ~(FBSD_SOCK_CLOEXEC | FBSD_SOCK_NONBLOCK | LINUX_SOCK_CLOEXEC | LINUX_SOCK_NONBLOCK);
    int fd = __sys_socketex("", domain, type, protocol);
    if (fd < 0) return fd;
    return apply_flags(fd, flags);
}

// A connect on a non-blocking socket answered EACCES at once on the console and sent nothing
// (runs 1 and 2: std's connect_timeout with FIONBIO), while every blocking connect worked. mio
// (tokio) and socket2 connect non-blocking sockets. So when the kernel answers EACCES on a
// non-blocking socket, the socket is made blocking, connected, and made non-blocking again; the
// caller sees a connection made at once (mio and std take a 0 from connect as connected).
extern int _connect(int s, const struct sockaddr *addr, gm_socklen_t len);
#define FBSD_EACCES 13

int connect(int s, const struct sockaddr *addr, gm_socklen_t len) {
    int r = _connect(s, addr, len);
    if (r == 0 || *__error() != FBSD_EACCES) return r;
    int fl = fcntl(s, FBSD_F_GETFL);
    if (fl < 0 || !(fl & FBSD_O_NONBLOCK)) {
        *__error() = FBSD_EACCES;
        return r;
    }
    int zero = 0, one = 1;
    fcntl(s, FBSD_F_SETFL, fl & ~FBSD_O_NONBLOCK);
    ioctl(s, FBSD_FIONBIO, &zero);
    r = _connect(s, addr, len);
    int e = *__error();
    fcntl(s, FBSD_F_SETFL, fl);
    ioctl(s, FBSD_FIONBIO, &one);
    *__error() = e;
    return r;
}

// A libkernel function by name, for the few that compat wraps under their own name and that
// libkernel exports under no other (kevent, socketpair): the handle of libkernel.sprx from the
// module list, then sceKernelDlsym.
extern int sceKernelGetModuleList(uint32_t *handles, size_t size, size_t *available);
struct gm_module_info {
    size_t size;
    char name[256];
    struct {
        void *address;
        uint32_t size;
        int32_t prot;
    } segment[4];
    uint32_t segment_count;
    uint8_t fingerprint[20];
};
extern int sceKernelGetModuleInfo(uint32_t handle, struct gm_module_info *info);

static void *libkernel_sym(const char *name) {
    static int kernel_handle = -1;
    if (kernel_handle < 0) {
        uint32_t handles[256];
        size_t n = 0;
        if (sceKernelGetModuleList(handles, sizeof handles / sizeof handles[0], &n) != 0) return NULL;
        for (size_t i = 0; i < n && kernel_handle < 0; i++) {
            struct gm_module_info info;
            for (size_t k = 0; k < sizeof info; k++) ((char *)&info)[k] = 0;
            info.size = sizeof info;
            if (sceKernelGetModuleInfo(handles[i], &info) != 0) continue;
            const char *want = "libkernel.sprx";
            size_t k = 0;
            while (want[k] && info.name[k] == want[k]) k++;
            if (!want[k] && !info.name[k]) kernel_handle = (int)handles[i];
        }
        if (kernel_handle < 0) return NULL;
    }
    void *fn = NULL;
    return sceKernelDlsym(kernel_handle, name, &fn) == 0 ? fn : NULL;
}

// kevent with EV_RECEIPT emulated: mio (tokio) registers every change with EV_RECEIPT and reads
// the receipts back. Console run 2: building a tokio runtime failed with EINVAL; if the kernel
// refuses EV_RECEIPT so, each change is applied alone without it and a receipt (EV_ERROR with
// the change's error number, 0 for done) is written for it, as FreeBSD's kernel would.
struct fbsd_kevent {
    uintptr_t ident;
    short filter;
    unsigned short flags;
    unsigned fflags;
    intptr_t data;
    void *udata;
};
_Static_assert(sizeof(struct fbsd_kevent) == 32, "FreeBSD 11's kevent is 32 bytes");
#define FBSD_EV_RECEIPT 0x0040
#define FBSD_EV_ERROR 0x4000

static volatile int kevent_emulated;

int gm_ps4_kevent_emulated(void) { return kevent_emulated; }

int kevent(int kq, const struct fbsd_kevent *ch, int nch, struct fbsd_kevent *ev, int nev,
           const struct timespec_fbsd *timeout) {
    static int (*real)(int, const struct fbsd_kevent *, int, struct fbsd_kevent *, int,
                       const struct timespec_fbsd *);
    if (!real) real = libkernel_sym("kevent");
    if (!real) {
        *__error() = 78;  // ENOSYS
        return -1;
    }
    struct fbsd_kevent copy[16];
    int receipt = 0;
    for (int i = 0; i < nch && i < 16; i++) {
        copy[i] = ch[i];
        if (ch[i].flags & FBSD_EV_RECEIPT) receipt = 1;
    }
    int r = real(kq, ch, nch, ev, nev, timeout);
    if (r >= 0 || !receipt || nch > 16 || *__error() != FBSD_EINVAL) return r;
    kevent_emulated++;
    struct timespec_fbsd zero = {0, 0};
    int out = 0;
    for (int i = 0; i < nch; i++) {
        struct fbsd_kevent c = copy[i];
        c.flags &= (unsigned short)~FBSD_EV_RECEIPT;
        int rr = real(kq, &c, 1, NULL, 0, &zero);
        int e = rr < 0 ? *__error() : 0;
        if (out < nev) {
            ev[out] = copy[i];
            ev[out].flags = FBSD_EV_ERROR;
            ev[out].data = e;
            out++;
        }
    }
    return out;
}

// socketpair: the FreeBSD 10 type flags taken off and applied as in socket (tokio's signal
// driver asks for SOCK_NONBLOCK | SOCK_CLOEXEC: console run 2, EINVAL).
int socketpair(int domain, int type, int protocol, int *sv) {
    static int (*real)(int, int, int, int *);
    if (!real) real = libkernel_sym("socketpair");
    if (!real) {
        *__error() = 78;
        return -1;
    }
    int flags = type & (FBSD_SOCK_CLOEXEC | FBSD_SOCK_NONBLOCK);
    if (type & LINUX_SOCK_CLOEXEC) flags |= FBSD_SOCK_CLOEXEC;
    if (type & LINUX_SOCK_NONBLOCK) flags |= FBSD_SOCK_NONBLOCK;
    type &= ~(FBSD_SOCK_CLOEXEC | FBSD_SOCK_NONBLOCK | LINUX_SOCK_CLOEXEC | LINUX_SOCK_NONBLOCK);
    int r = real(domain, type, protocol, sv);
    if (r != 0) return r;
    if (apply_flags(sv[0], flags) < 0) {
        int e = *__error();
        close(sv[1]);
        *__error() = e;
        return -1;
    }
    if (apply_flags(sv[1], flags) < 0) {
        int e = *__error();
        close(sv[0]);
        *__error() = e;
        return -1;
    }
    return 0;
}

// The end of a program: libkernel's _exit raises SIGSYS for an application (console run 2:
// selftest 2 ended in a crash report after its last line), so, as ps4-kit does, the program
// ends with sceSystemServiceLoadExec("exit"), from libSceSystemService loaded on first use.
// musl's exit (atexit handlers, stdio flush) calls this _Exit last. If the module or the call
// is not there, libkernel's _exit.
extern void _exit(int code) __attribute__((noreturn));

void _Exit(int code) {
    int h = load_system_module("libSceSystemService.sprx");
    void *fn = NULL;
    if (h >= 0 && sceKernelDlsym(h, "sceSystemServiceLoadExec", &fn) == 0 && fn) {
        char buf[64] = "[gm-ps4] exit code ";
        int k = 19, c = code < 0 ? -code : code;
        char d[12];
        int nd = 0;
        do d[nd++] = (char)('0' + c % 10); while ((c /= 10) && nd < 11);
        if (code < 0) buf[k++] = '-';
        while (nd) buf[k++] = d[--nd];
        buf[k++] = '\n';
        buf[k] = 0;
        sceKernelDebugOutText(0, buf);
        ((int (*)(const char *, const char *const *))fn)("exit", NULL);
    }
    _exit(code);
}

// libc.a's accept4 is a musl stub returning ENOSYS; std and socket2 use it on FreeBSD.
int accept4(int s, struct sockaddr *addr, gm_socklen_t *len, int flags) {
    if (flags & ~(FBSD_SOCK_CLOEXEC | FBSD_SOCK_NONBLOCK)) {
        *__error() = FBSD_EINVAL;
        return -1;
    }
    int fd = accept(s, addr, len);
    if (fd < 0) return fd;
    return apply_flags(fd, flags);
}

// libc.a's recvmmsg and sendmmsg are musl stubs returning ENOSYS; quinn-udp's FreeBSD path
// receives every datagram with recvmmsg. Here they are loops of the kernel's recvmsg and
// sendmsg, with FreeBSD's struct mmsghdr (the libc crate's): a 48-byte msghdr and an ssize_t.
// recvmmsg: the first message as the flags say, the rest without waiting when MSG_WAITFORONE
// is given (quinn's sockets are non-blocking anyway); the timeout is not supported (quinn
// passes none). Both return how many messages went, or -1 with errno when the first failed.
struct gm_iovec;
struct fbsd_msghdr {
    void *msg_name;
    gm_socklen_t msg_namelen;
    struct gm_iovec *msg_iov;
    int msg_iovlen;
    void *msg_control;
    gm_socklen_t msg_controllen;
    int msg_flags;
};
struct fbsd_mmsghdr {
    struct fbsd_msghdr msg_hdr;
    long msg_len;
};
_Static_assert(sizeof(struct fbsd_msghdr) == 48, "FreeBSD's msghdr is 48 bytes");
_Static_assert(sizeof(struct fbsd_mmsghdr) == 56, "FreeBSD's mmsghdr is 56 bytes");

extern long recvmsg(int s, struct fbsd_msghdr *msg, int flags);
extern long sendmsg(int s, const struct fbsd_msghdr *msg, int flags);

#define FBSD_MSG_DONTWAIT 0x80
#define FBSD_MSG_WAITFORONE 0x80000

long recvmmsg(int s, struct fbsd_mmsghdr *v, size_t n, int flags, const struct timespec_fbsd *t) {
    if (t != NULL) {
        *__error() = FBSD_EINVAL;
        return -1;
    }
    size_t i = 0;
    for (; i < n; i++) {
        int f = flags & ~FBSD_MSG_WAITFORONE;
        if (i > 0 && (flags & FBSD_MSG_WAITFORONE)) f |= FBSD_MSG_DONTWAIT;
        long r = recvmsg(s, &v[i].msg_hdr, f);
        if (r < 0) {
            if (i == 0) return -1;
            break;
        }
        v[i].msg_len = r;
    }
    return (long)i;
}

// The console's kernel refuses some control messages on sendmsg that FreeBSD takes (console run
// 1: an IP_TOS message gave ENOPROTOOPT); quinn-udp attaches IP_TOS (ECN) and IP_SENDSRCADDR to
// every datagram and treats that error as fatal. So sendmsg here is libkernel's _sendmsg, and
// when it fails with ENOPROTOOPT, EINVAL or EOPNOTSUPP on a message that carries control
// messages, it finds the one the kernel refuses (sending without each in turn, then without
// all), remembers its (level, type) and leaves it out of every later message: the datagram goes
// out without that option (no ECN mark, no source address), as on a kernel without it.
extern long _sendmsg(int s, const struct fbsd_msghdr *msg, int flags);

#define FBSD_ENOPROTOOPT 42
#define FBSD_EOPNOTSUPP 45
#define GM_MAX_BAD 8

struct fbsd_cmsghdr {
    gm_socklen_t cmsg_len;
    int cmsg_level;
    int cmsg_type;
};
#define CM_ALIGN(n) (((n) + 7) & ~(size_t)7)

static volatile int bad_level[GM_MAX_BAD], bad_type[GM_MAX_BAD];
static volatile int bad_count;

int gm_ps4_sendmsg_dropped(int i, int *level, int *type) {
    if (i < 0 || i >= bad_count) return 0;
    *level = bad_level[i];
    *type = bad_type[i];
    return 1;
}

static int is_bad(int level, int type) {
    for (int i = 0; i < bad_count; i++)
        if (bad_level[i] == level && bad_type[i] == type) return 1;
    return 0;
}

static void mark_bad(int level, int type) {
    if (!is_bad(level, type) && bad_count < GM_MAX_BAD) {
        bad_level[bad_count] = level;
        bad_type[bad_count] = type;
        bad_count++;
    }
}

// Copies the control messages of m into buf, leaving out the bad ones and the one at index skip
// (-1: none, -2: all); returns the new length.
static size_t filter_cmsgs(const struct fbsd_msghdr *m, unsigned char *buf, size_t cap, int skip) {
    const unsigned char *p = m->msg_control, *end = p + m->msg_controllen;
    size_t out = 0;
    int i = 0;
    while (skip != -2 && p + sizeof(struct fbsd_cmsghdr) <= end) {
        const struct fbsd_cmsghdr *c = (const struct fbsd_cmsghdr *)p;
        if (c->cmsg_len < sizeof(struct fbsd_cmsghdr)) break;
        size_t space = CM_ALIGN(c->cmsg_len);
        if (i != skip && !is_bad(c->cmsg_level, c->cmsg_type) && out + space <= cap) {
            for (size_t k = 0; k < c->cmsg_len && p + k < end; k++) buf[out + k] = p[k];
            for (size_t k = c->cmsg_len; k < space; k++) buf[out + k] = 0;
            out += space;
        }
        p += space;
        i++;
    }
    return out;
}

static long send_filtered(int s, const struct fbsd_msghdr *m, int flags, int skip) {
    unsigned char buf[512] __attribute__((aligned(8)));
    struct fbsd_msghdr copy = *m;
    copy.msg_controllen = (gm_socklen_t)filter_cmsgs(m, buf, sizeof buf, skip);
    copy.msg_control = copy.msg_controllen ? buf : NULL;
    return _sendmsg(s, &copy, flags);
}

long sendmsg(int s, const struct fbsd_msghdr *m, int flags) {
    if (m->msg_control == NULL || m->msg_controllen == 0 || m->msg_controllen > 512) return _sendmsg(s, m, flags);
    long r = bad_count ? send_filtered(s, m, flags, -1) : _sendmsg(s, m, flags);
    if (r >= 0) return r;
    int e = *__error();
    if (e != FBSD_ENOPROTOOPT && e != FBSD_EINVAL && e != FBSD_EOPNOTSUPP) return r;
    // Which one? Without each control message in turn.
    const unsigned char *p = m->msg_control, *end = p + m->msg_controllen;
    for (int i = 0; p + sizeof(struct fbsd_cmsghdr) <= end && i < 8; i++) {
        const struct fbsd_cmsghdr *c = (const struct fbsd_cmsghdr *)p;
        if (c->cmsg_len < sizeof(struct fbsd_cmsghdr)) break;
        if (!is_bad(c->cmsg_level, c->cmsg_type)) {
            long r2 = send_filtered(s, m, flags, i);
            if (r2 >= 0) {
                mark_bad(c->cmsg_level, c->cmsg_type);
                return r2;
            }
        }
        p += CM_ALIGN(c->cmsg_len);
    }
    long r3 = send_filtered(s, m, flags, -2);
    if (r3 >= 0) {
        for (p = m->msg_control; p + sizeof(struct fbsd_cmsghdr) <= end;) {
            const struct fbsd_cmsghdr *c = (const struct fbsd_cmsghdr *)p;
            if (c->cmsg_len < sizeof(struct fbsd_cmsghdr)) break;
            mark_bad(c->cmsg_level, c->cmsg_type);
            p += CM_ALIGN(c->cmsg_len);
        }
        return r3;
    }
    *__error() = e;
    return r;
}

// The kernel has no F_DUPFD_CLOEXEC (FreeBSD 10; console run 1: EINVAL), which std's try_clone
// and socket2 use: F_DUPFD and F_SETFD instead. Everything else goes to libkernel's _fcntl.
extern int _fcntl(int fd, int cmd, ...);
extern int dup(int fd);
#define FBSD_F_DUPFD 0
#define FBSD_F_DUPFD_CLOEXEC 17

int fcntl(int fd, int cmd, ...) {
    __builtin_va_list ap;
    __builtin_va_start(ap, cmd);
    long arg = __builtin_va_arg(ap, long);
    __builtin_va_end(ap);
    if (cmd != FBSD_F_DUPFD_CLOEXEC) return _fcntl(fd, cmd, arg);
    int r = _fcntl(fd, FBSD_F_DUPFD_CLOEXEC, arg);
    if (r >= 0 || *__error() != FBSD_EINVAL) return r;
    r = _fcntl(fd, FBSD_F_DUPFD, arg);
    // Console run 2: F_DUPFD gives EINVAL as well. dup takes the lowest free number instead of
    // one at or above arg, which only matters to a program that keeps low numbers free.
    if (r < 0 && *__error() == FBSD_EINVAL) r = dup(fd);
    if (r >= 0) _fcntl(r, FBSD_F_SETFD, FBSD_FD_CLOEXEC);
    return r;
}

// libkernel's lstat answers EPERM in the sandbox (console run 1); std's symlink_metadata,
// DirEntry::metadata and remove_dir_all depend on it. stat instead: the same answer for all but
// a symbolic link, which the console's sandbox does not give a program to make.
extern int stat(const char *path, void *sb);

int lstat(const char *path, void *sb) { return stat(path, sb); }

long sendmmsg(int s, struct fbsd_mmsghdr *v, size_t n, int flags) {
    size_t i = 0;
    for (; i < n; i++) {
        long r = sendmsg(s, &v[i].msg_hdr, flags);
        if (r < 0) {
            if (i == 0) return -1;
            break;
        }
        v[i].msg_len = r;
    }
    return (long)i;
}

// OpenOrbis' getaddrinfo (musl's resolver in libc.a) asks libSceNet for the console's DNS
// servers. A program that links libSceNet needs the module loaded before its first call (the
// net_http sample loads it through libSceSysmodule), so instead it is loaded here, on the first
// name lookup only, and asked through dlsym: a program that never resolves a name never loads
// it, and one whose load fails gets an error (no DNS) instead of an eboot that does not start.
// State for the self-test: 0 not tried, 1 found, negative the step that failed.
static volatile int net_state;
static int (*net_dns_info)(void *info, int flags);

int gm_ps4_net_state(void) { return net_state; }

int sceNetGetDnsInfo(void *info, int flags) {
    if (net_state == 0) {
        int h = load_system_module("libSceNet.sprx");
        void *fn = NULL;
        if (h < 0) {
            net_state = -1;
        } else if (sceKernelDlsym(h, "sceNetGetDnsInfo", &fn) != 0 || !fn) {
            net_state = -2;
        } else {
            net_dns_info = (int (*)(void *, int))fn;
            net_state = 1;
        }
    }
    if (net_state != 1) return -1;
    return net_dns_info(info, flags);
}

// For the self-test's network probe (console run 1: TCP connect to the LAN gave EACCES): a
// TCP connection made through libSceNet's own calls, as Sony's libraries make them. Returns 0
// when connected, else the first failing call's result (an SCE error code, 0x8041xxxx), and the
// step in *step (1 load, 2 dlsym, 3 sceNetSocket, 4 sceNetConnect).
int gm_ps4_scenet_tcp(uint32_t ip_be, uint16_t port_be, int *step) {
    int h = load_system_module("libSceNet.sprx");
    *step = 1;
    if (h < 0) return h;
    int (*init)(void) = NULL;
    int (*sock)(const char *, int, int, int) = NULL;
    int (*conn)(int, const void *, gm_socklen_t) = NULL;
    int (*close_)(int) = NULL;
    *step = 2;
    if (sceKernelDlsym(h, "sceNetInit", (void **)&init) != 0 || sceKernelDlsym(h, "sceNetSocket", (void **)&sock) != 0 ||
        sceKernelDlsym(h, "sceNetConnect", (void **)&conn) != 0 || sceKernelDlsym(h, "sceNetSocketClose", (void **)&close_) != 0)
        return -1;
    init();
    *step = 3;
    int s = sock("gm-scenet", 2, 1, 0);  // AF_INET, SOCK_STREAM
    if (s < 0) return s;
    unsigned char sa[16] = {16, 2};
    sa[2] = (unsigned char)(port_be & 0xff);
    sa[3] = (unsigned char)(port_be >> 8);
    for (int i = 0; i < 4; i++) sa[4 + i] = (unsigned char)(ip_be >> (8 * i));
    *step = 4;
    int r = conn(s, sa, 16);
    close_(s);
    return r;
}

// For the self-test's DNS probe: a name through libSceNet's resolver, as ps4-kit's runtime asks
// it (sceNetInit, a pool, a resolver, StartNtoa with 5 s and 2 retries). Returns the result of
// StartNtoa (or of the step before it that failed) and the address in *addr (network order).
int gm_ps4_scenet_resolve(const char *name, uint32_t *addr) {
    int h = load_system_module("libSceNet.sprx");
    if (h < 0) return h;
    int (*init)(void) = NULL;
    int (*pool_create)(const char *, int, int) = NULL;
    int (*res_create)(const char *, int, int) = NULL;
    int (*ntoa)(int, const char *, uint32_t *, int, int, int) = NULL;
    int (*res_destroy)(int) = NULL;
    if (sceKernelDlsym(h, "sceNetInit", (void **)&init) != 0 || sceKernelDlsym(h, "sceNetPoolCreate", (void **)&pool_create) != 0 ||
        sceKernelDlsym(h, "sceNetResolverCreate", (void **)&res_create) != 0 ||
        sceKernelDlsym(h, "sceNetResolverStartNtoa", (void **)&ntoa) != 0 ||
        sceKernelDlsym(h, "sceNetResolverDestroy", (void **)&res_destroy) != 0)
        return -2;
    init();
    static int pool = -1;
    if (pool < 0) pool = pool_create("gm-dns", 64 * 1024, 0);
    if (pool < 0) return pool;
    int rid = res_create("gm-dns", pool, 0);
    if (rid < 0) return rid;
    *addr = 0;
    int r = ntoa(rid, name, addr, 5 * 1000 * 1000, 2, 0);
    res_destroy(rid);
    return r;
}

// getaddrinfo and freeaddrinfo over libSceNet's resolver. libc.a's (musl's) resolver ends every
// name lookup in EACCES on the console (runs 1 and 2), while libSceNet's resolver answers in
// 30 ms (run 2). This replaces both functions for every caller (std's to_socket_addrs among
// them): numeric IPv4 and IPv6 addresses, "localhost", a NULL host (AI_PASSIVE: the wildcard,
// else loopback), names through libSceNet (IPv4 only), numeric services and a few names of
// them. The struct is musl's addrinfo (ai_addr before ai_canonname), as the patched libc crate
// has it; error codes are musl's EAI_* values, so libc.a's gai_strerror still names them.
// Each list is one block (freeaddrinfo frees it whole); ai_canonname is never filled.
extern void *calloc(size_t n, size_t size);
extern void free(void *p);
extern int inet_pton(int af, const char *src, void *dst);

struct gm_addrinfo {
    int ai_flags, ai_family, ai_socktype, ai_protocol;
    gm_socklen_t ai_addrlen;
    void *ai_addr;
    char *ai_canonname;
    struct gm_addrinfo *ai_next;
};
_Static_assert(sizeof(struct gm_addrinfo) == 48, "musl's addrinfo is 48 bytes");

struct gm_ai_slot {
    struct gm_addrinfo ai;
    unsigned char sa[28];  // FreeBSD sockaddr_in (16) or sockaddr_in6 (28)
};

#define GM_AF_UNSPEC 0
#define GM_AF_INET 2
#define GM_AF_INET6 28
#define GM_SOCK_STREAM 1
#define GM_SOCK_DGRAM 2
#define GM_IPPROTO_TCP 6
#define GM_IPPROTO_UDP 17
#define GM_AI_PASSIVE 0x01
#define GM_AI_NUMERICHOST 0x04
#define GM_AI_NUMERICSERV 0x400
#define GM_EAI_NONAME (-2)
#define GM_EAI_FAMILY (-6)
#define GM_EAI_SOCKTYPE (-7)
#define GM_EAI_SERVICE (-8)
#define GM_EAI_MEMORY (-10)

int gm_ps4_scenet_resolve(const char *name, uint32_t *addr);

static int eq_nocase(const char *a, const char *b) {
    for (; *a && *b; a++, b++) {
        char x = *a >= 'A' && *a <= 'Z' ? (char)(*a + 32) : *a;
        if (x != *b) return 0;
    }
    return *a == *b;
}

static int service_port(const char *serv, int flags, int *port) {
    *port = 0;
    if (!serv || !*serv) return 0;
    long v = 0;
    const char *p = serv;
    while (*p >= '0' && *p <= '9' && v <= 65535) v = v * 10 + (*p++ - '0');
    if (!*p && v <= 65535) {
        *port = (int)v;
        return 0;
    }
    if (flags & GM_AI_NUMERICSERV) return GM_EAI_NONAME;
    if (eq_nocase(serv, "http")) *port = 80;
    else if (eq_nocase(serv, "https")) *port = 443;
    else if (eq_nocase(serv, "domain")) *port = 53;
    else return GM_EAI_SERVICE;
    return 0;
}

int getaddrinfo(const char *host, const char *serv, const struct gm_addrinfo *hints, struct gm_addrinfo **res) {
    int family = hints ? hints->ai_family : GM_AF_UNSPEC;
    int socktype = hints ? hints->ai_socktype : 0;
    int protocol = hints ? hints->ai_protocol : 0;
    int flags = hints ? hints->ai_flags : 0;
    if (family != GM_AF_UNSPEC && family != GM_AF_INET && family != GM_AF_INET6) return GM_EAI_FAMILY;
    if (socktype != 0 && socktype != GM_SOCK_STREAM && socktype != GM_SOCK_DGRAM) return GM_EAI_SOCKTYPE;
    int port, e = service_port(serv, flags, &port);
    if (e) return e;
    if (!host && !serv) return GM_EAI_NONAME;

    // Up to two addresses: (family, 16 bytes of address).
    int fam[2];
    unsigned char addr[2][16] = {{0}};
    int n = 0;
    int want4 = family != GM_AF_INET6, want6 = family != GM_AF_INET;
    if (!host) {
        if (want4) {
            fam[n] = GM_AF_INET;
            if (!(flags & GM_AI_PASSIVE)) addr[n][0] = 127, addr[n][3] = 1;
            n++;
        }
        if (want6) {
            fam[n] = GM_AF_INET6;
            if (!(flags & GM_AI_PASSIVE)) addr[n][15] = 1;
            n++;
        }
    } else if (want4 && inet_pton(GM_AF_INET, host, addr[0]) == 1) {
        fam[n++] = GM_AF_INET;
    } else if (want6 && inet_pton(GM_AF_INET6, host, addr[0]) == 1) {
        fam[n++] = GM_AF_INET6;
    } else if (flags & GM_AI_NUMERICHOST) {
        return GM_EAI_NONAME;
    } else if (eq_nocase(host, "localhost")) {
        if (want4) {
            fam[n] = GM_AF_INET;
            addr[n][0] = 127, addr[n][3] = 1;
            n++;
        }
        if (want6) {
            fam[n] = GM_AF_INET6;
            addr[n][15] = 1;
            n++;
        }
    } else {
        uint32_t a = 0;
        if (!want4 || gm_ps4_scenet_resolve(host, &a) < 0 || a == 0) return GM_EAI_NONAME;
        fam[n] = GM_AF_INET;
        for (int i = 0; i < 4; i++) addr[n][i] = (unsigned char)(a >> (8 * i));
        n++;
    }

    int types[2], protos[2], nt = 0;
    if (socktype == 0 || socktype == GM_SOCK_STREAM) types[nt] = GM_SOCK_STREAM, protos[nt++] = GM_IPPROTO_TCP;
    if (socktype == 0 || socktype == GM_SOCK_DGRAM) types[nt] = GM_SOCK_DGRAM, protos[nt++] = GM_IPPROTO_UDP;
    struct gm_ai_slot *s = calloc((size_t)(n * nt), sizeof *s);
    if (!s) return GM_EAI_MEMORY;
    int k = 0;
    for (int i = 0; i < n; i++)
        for (int j = 0; j < nt; j++, k++) {
            struct gm_ai_slot *x = &s[k];
            x->ai.ai_family = fam[i];
            x->ai.ai_socktype = types[j];
            x->ai.ai_protocol = protocol ? protocol : protos[j];
            x->ai.ai_addr = x->sa;
            x->ai.ai_next = k + 1 < n * nt ? &s[k + 1].ai : NULL;
            x->sa[2] = (unsigned char)(port >> 8), x->sa[3] = (unsigned char)port;
            if (fam[i] == GM_AF_INET) {
                x->ai.ai_addrlen = 16;
                x->sa[0] = 16, x->sa[1] = GM_AF_INET;
                for (int b = 0; b < 4; b++) x->sa[4 + b] = addr[i][b];
            } else {
                x->ai.ai_addrlen = 28;
                x->sa[0] = 28, x->sa[1] = GM_AF_INET6;
                for (int b = 0; b < 16; b++) x->sa[8 + b] = addr[i][b];
            }
        }
    *res = &s[0].ai;
    return 0;
}

void freeaddrinfo(struct gm_addrinfo *p) {
    free(p);  // the first entry is the start of its block
}

// libc.a's clock_nanosleep is musl's with the clock and TIMER_ABSTIME ignored: an absolute
// deadline would be slept as a duration. std's sleep and sleep_until use it on FreeBSD.
// Returns the error number, as POSIX says.
int clock_nanosleep(int clock, int flags, const struct timespec_fbsd *req,
                    struct timespec_fbsd *rem) {
    struct timespec_fbsd d = *req;
    if (flags & FBSD_TIMER_ABSTIME) {
        struct timespec_fbsd now;
        if (clock_gettime(clock, &now) != 0) return *__error();
        d.tv_sec = req->tv_sec - now.tv_sec;
        d.tv_nsec = req->tv_nsec - now.tv_nsec;
        if (d.tv_nsec < 0) {
            d.tv_nsec += 1000000000L;
            d.tv_sec -= 1;
        }
        if (d.tv_sec < 0) return 0;
        rem = NULL;
    }
    if (nanosleep(&d, rem) != 0) return *__error();
    return 0;
}
