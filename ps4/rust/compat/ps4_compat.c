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

// FreeBSD's arc4random_buf never fails. With no source of randomness the program cannot
// keep that promise (hash map seeds, TLS keys), so it says so in the log and stops.
void arc4random_buf(void *buf, size_t n) {
    int src = random_source;
    if (src != 2 && arandom(buf, n) == 0) {
        random_source = 1;
        return;
    }
    if (urandom(buf, n) == 0) {
        random_source = 2;
        return;
    }
    sceKernelDebugOutText(0, "[gm-ps4] arc4random_buf: neither kern.arandom nor /dev/urandom works\n");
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

static int apply_flags(int fd, int flags) {
    if (flags & FBSD_SOCK_CLOEXEC) fcntl(fd, FBSD_F_SETFD, FBSD_FD_CLOEXEC);
    if (flags & FBSD_SOCK_NONBLOCK) {
        int fl = fcntl(fd, FBSD_F_GETFL);
        if (fl < 0 || fcntl(fd, FBSD_F_SETFL, fl | FBSD_O_NONBLOCK) < 0) {
            int e = *__error();
            close(fd);
            *__error() = e;
            return -1;
        }
    }
    return fd;
}

// The type flags SOCK_CLOEXEC and SOCK_NONBLOCK came with FreeBSD 10; the console's kernel
// is FreeBSD 9 based, and libc.a's socket knows only Linux's values of them. std, mio and
// socket2 pass FreeBSD's. They are taken off the type and applied with fcntl, always (the
// same on every firmware, whether or not its kernel knows them).
int socket(int domain, int type, int protocol) {
    int flags = type & (FBSD_SOCK_CLOEXEC | FBSD_SOCK_NONBLOCK);
    int fd = __sys_socketex("", domain, type & ~flags, protocol);
    if (fd < 0) return fd;
    return apply_flags(fd, flags);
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
extern int sceKernelLoadStartModule(const char *path, size_t argc, const void *argv, uint32_t flags,
                                    void *opt, int *res);
extern int sceKernelDlsym(int handle, const char *symbol, void **addr);
extern const char *sceKernelGetFsSandboxRandomWord(void);

static volatile int net_state;
static int (*net_dns_info)(void *info, int flags);

int gm_ps4_net_state(void) { return net_state; }

int sceNetGetDnsInfo(void *info, int flags) {
    if (net_state == 0) {
        char path[96] = "/";
        const char *word = sceKernelGetFsSandboxRandomWord();
        size_t n = 1;
        for (size_t i = 0; word && word[i] && n < 40; i++) path[n++] = word[i];
        const char *rest = "/common/lib/libSceNet.sprx";
        for (size_t i = 0; rest[i]; i++) path[n++] = rest[i];
        path[n] = 0;
        int h = sceKernelLoadStartModule(path, 0, NULL, 0, NULL, NULL);
        if (h < 0) h = sceKernelLoadStartModule("libSceNet.sprx", 0, NULL, 0, NULL, NULL);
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
