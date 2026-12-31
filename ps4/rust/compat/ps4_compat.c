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
extern long write(int fd, const void *buf, size_t n);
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
#define FBSD_O_WRONLY 0x0001
#define FBSD_O_CREAT 0x0200
#define FBSD_O_TRUNC 0x0400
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

#define FBSD_FIONBIO 0x8004667eUL
extern int setsockopt(int s, int level, int name, const void *val, gm_socklen_t len);
extern int getsockopt(int s, int level, int name, void *val, gm_socklen_t *len);
#define FBSD_SOL_SOCKET 0xffff
#define FBSD_SO_TYPE 0x1008
#define SCE_SO_NBIO 0x1200  // libSceNet's own "non-blocking I/O" socket option

// Non-blocking sockets. The console's kernel refuses FIONBIO on sockets (EACCES; console runs 3
// and 4), and fcntl F_SETFL O_NONBLOCK, which the kernel carries out with the same FIONBIO, then
// answers -1 and leaves the socket blocking (F_GETFL shows the flag all the same). libSceNet's
// own socket option SO_NBIO (0x1200) works (run 4: recv answers EAGAIN in 2 us on TCP and UDP).
// So compat's ioctl and fcntl answer a socket's FIONBIO and F_SETFL by SO_NBIO: std's
// set_nonblocking (FIONBIO), socket2's and mio's (fcntl), and SOCK_NONBLOCK below all work.
static volatile unsigned char nonblocking_fd[4096];  // which sockets compat made non-blocking
static volatile int nonblocking_how[4];  // the self-test reads which way worked: 1 FIONBIO, 2 SO_NBIO

int gm_ps4_nonblocking_how(int i) { return i >= 0 && i < 4 ? nonblocking_how[i] : 0; }

static void say_line(const char *a, long n);

// The first few failing calls of compat's ioctl and fcntl, in the kernel log (a program's
// "Invalid argument" then names its call).
static volatile int failures_logged;

static void log_failure(const char *call, long fd, long cmd, long arg, int err) {
    if (failures_logged >= 24) return;
    failures_logged++;
    char text[120];
    int k = 0;
    const char *parts[] = {call, " fd ", NULL, " cmd ", NULL, " arg ", NULL, " -> errno ", NULL};
    long nums[] = {0, 0, fd, 0, cmd, 0, arg, 0, err};
    for (int p = 0; p < 9; p++) {
        if (parts[p]) {
            for (int i = 0; parts[p][i] && k < 100; i++) text[k++] = parts[p][i];
        } else {
            char d[24];
            int nd = 0;
            unsigned long u = nums[p] < 0 ? (unsigned long)-nums[p] : (unsigned long)nums[p];
            do d[nd++] = (char)('0' + u % 10); while ((u /= 10) && nd < 22);
            if (nums[p] < 0) text[k++] = '-';
            while (nd && k < 116) text[k++] = d[--nd];
        }
    }
    text[k] = 0;
    say_line(text, -9999);
}

static int is_socket(int fd) {
    int type = 0;
    gm_socklen_t len = sizeof type;
    return getsockopt(fd, FBSD_SOL_SOCKET, FBSD_SO_TYPE, &type, &len) == 0;
}

static int so_nbio(int fd, int on) {
    int v = on ? 1 : 0;
    if (setsockopt(fd, FBSD_SOL_SOCKET, SCE_SO_NBIO, &v, sizeof v) != 0) return -1;
    nonblocking_how[2]++;
    if (fd >= 0 && fd < 4096) nonblocking_fd[fd] = (unsigned char)(on ? 1 : 0);
    return 0;
}

extern int _ioctl(int fd, unsigned long req, ...);

int ioctl(int fd, unsigned long req, ...) {
    __builtin_va_list ap;
    __builtin_va_start(ap, req);
    void *arg = __builtin_va_arg(ap, void *);
    __builtin_va_end(ap);
    int r = _ioctl(fd, req, arg);
    if (r == 0) {
        if (req == FBSD_FIONBIO) nonblocking_how[1]++;
        return 0;
    }
    int e = *__error();
    if (req == FBSD_FIONBIO && arg && is_socket(fd) && so_nbio(fd, *(int *)arg) == 0) return 0;
    if (e != 25) log_failure("ioctl", fd, (long)req, 0, e);  // not ENOTTY (musl's isatty)
    *__error() = e;
    return r;
}

int gm_ps4_set_nonblocking(int fd, int on) {
    int v = on ? 1 : 0;
    return ioctl(fd, FBSD_FIONBIO, &v);
}

static int apply_flags(int fd, int flags) {
    if (flags & FBSD_SOCK_CLOEXEC) fcntl(fd, FBSD_F_SETFD, FBSD_FD_CLOEXEC);
    if ((flags & FBSD_SOCK_NONBLOCK) && gm_ps4_set_nonblocking(fd, 1) != 0) {
        int e = *__error();
        close(fd);
        *__error() = e;
        return -1;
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
    if (s < 0 || s >= 4096 || !nonblocking_fd[s]) {
        *__error() = FBSD_EACCES;
        return r;
    }
    gm_ps4_set_nonblocking(s, 0);
    r = _connect(s, addr, len);
    int e = *__error();
    gm_ps4_set_nonblocking(s, 1);
    *__error() = e;
    return r;
}

// A libkernel function by name, for the one that compat wraps under its own name and that
// libkernel exports under no other (socketpair): sceKernelDlsym in the modules of the process,
// first those named libkernel* (libkernel.sprx, libkernel_web.sprx, libkernel_sys.sprx), then any.
// compat_start (a constructor) looks it up at the program's start and says in the kernel log
// where it was found, or loudly that it was not.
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

static char sym_module[64];

static void *libkernel_sym(const char *name) {
    uint32_t handles[256];
    size_t n = 0;
    if (sceKernelGetModuleList(handles, sizeof handles / sizeof handles[0], &n) != 0) return NULL;
    if (n > 256) n = 256;
    for (int pass = 0; pass < 2; pass++) {
        for (size_t i = 0; i < n; i++) {
            struct gm_module_info info;
            for (size_t k = 0; k < sizeof info; k++) ((char *)&info)[k] = 0;
            info.size = sizeof info;
            int known = sceKernelGetModuleInfo(handles[i], &info) == 0;
            const char *want = "libkernel";
            size_t k = 0;
            while (want[k] && info.name[k] == want[k]) k++;
            if (pass == 0 && (!known || want[k])) continue;
            void *fn = NULL;
            if (sceKernelDlsym((int)handles[i], name, &fn) == 0 && fn) {
                for (k = 0; k < sizeof sym_module - 1 && info.name[k]; k++) sym_module[k] = info.name[k];
                sym_module[k] = 0;
                if (!known) {
                    const char *u = "(module without info)";
                    for (k = 0; u[k]; k++) sym_module[k] = u[k];
                    sym_module[k] = 0;
                }
                return fn;
            }
        }
    }
    return NULL;
}

// EV_RECEIPT: the console's kernel takes it (console runs 3 and 4), so kevent is libkernel's own;
// compat no longer wraps it. The self-tests still ask how often it was emulated: never.
int gm_ps4_kevent_emulated(void) { return 0; }

static int (*real_socketpair)(int, int, int, int *);

static void say_hex(const char *a, const char *b, unsigned long v) {
    char text[160];
    int k = 0;
    for (int i = 0; a[i] && k < 60; i++) text[k++] = a[i];
    for (int i = 0; b[i] && k < 120; i++) text[k++] = b[i];
    text[k++] = ' ';
    text[k++] = '0';
    text[k++] = 'x';
    for (int s = 60; s >= 0; s -= 4) {
        int d = (int)((v >> s) & 15);
        if (d || s == 0 || text[k - 1] != 'x') text[k++] = (char)(d < 10 ? '0' + d : 'a' + d - 10);
    }
    text[k] = 0;
    say_line(text, -9999);
}

__attribute__((constructor)) static void compat_start(void) {
    real_socketpair = libkernel_sym("socketpair");
    if (real_socketpair)
        say_hex("compat: socketpair from ", sym_module, (unsigned long)real_socketpair);
    else
        say_line("compat: socketpair NOT FOUND in any module: socketpair() fails with ENOSYS", -9999);
}

// socketpair: the FreeBSD 10 type flags taken off and applied as in socket (tokio's signal
// driver asks for SOCK_NONBLOCK | SOCK_CLOEXEC: console run 2, EINVAL).
int socketpair(int domain, int type, int protocol, int *sv) {
    int (*real)(int, int, int, int *) = real_socketpair;
    if (!real) real = real_socketpair = libkernel_sym("socketpair");
    if (!real) {
        say_line("compat: socketpair called, NOT FOUND: ENOSYS", -9999);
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
// ends with sceSystemServiceLoadExec("exit"), from libSceSystemService loaded on first use
// (run 3: a clean end). musl's exit (atexit handlers, stdio flush) calls this _Exit last.
//
// A chain of programs for one start at the console (GM_PS4_CHAIN builds): when /data/gm-port/chain/list.txt names
// eboots (one path per line) and /data/gm-port/chain/pos.txt holds the number of the next one
// (0-based), the end of a program, by exit or by abort (a panic), counts pos.txt on and starts
// that eboot in its place instead. So a failure in one part still leaves the next one running.
extern void _exit(int code) __attribute__((noreturn));
extern int raise(int sig);
extern int unlink(const char *path);

static void say_line(const char *a, long n) {
    char buf[200];
    int k = 0;
    const char *pre = "[gm-ps4] ";
    for (int i = 0; pre[i]; i++) buf[k++] = pre[i];
    for (int i = 0; a[i] && k < 150; i++) buf[k++] = a[i];
    if (n != -9999) {
        char d[24];
        int nd = 0;
        unsigned long u = n < 0 ? (unsigned long)-n : (unsigned long)n;
        do d[nd++] = (char)('0' + u % 10); while ((u /= 10) && nd < 22);
        if (n < 0) buf[k++] = '-';
        while (nd) buf[k++] = d[--nd];
    }
    buf[k++] = '\n';
    buf[k] = 0;
    sceKernelDebugOutText(0, buf);
}

// sceSystemServiceLoadExec(path); when the shell takes it, waits up to 10 s for the shell to end
// the process (as ps4-kit's exit does: the call may return before the kill, and nothing else may
// run in between, least of all a second LoadExec). -1 when the call was refused, 1 when the
// shell took it but the process was still there after 10 s.
static int load_exec(const char *path) {
    int h = load_system_module("libSceSystemService.sprx");
    void *fn = NULL;
    if (h < 0 || sceKernelDlsym(h, "sceSystemServiceLoadExec", &fn) != 0 || !fn) return -1;
    if (((int (*)(const char *, const char *const *))fn)(path, NULL) < 0) return -1;
    for (int i = 0; i < 100; i++) {
        struct timespec_fbsd d = {0, 100000000};
        nanosleep(&d, NULL);
    }
    return 1;
}

// 0: no chain; 2: a chain whose last program this was; -1: LoadExec refused the next one; 1: the
// shell took it (and has not ended us).
__attribute__((unused)) static int chain_next_list(void) {
    static char list[2048], next[256];
    int f = open("/data/gm-port/chain/list.txt", FBSD_O_RDONLY);
    if (f < 0) return 0;
    long n = read(f, list, sizeof list - 1);
    close(f);
    if (n <= 0) return 0;
    list[n] = 0;
    char num[16] = {0};
    f = open("/data/gm-port/chain/pos.txt", FBSD_O_RDONLY);
    if (f < 0) return 0;
    long m = read(f, num, sizeof num - 1);
    close(f);
    int pos = 0;
    for (long i = 0; i < m && num[i] >= '0' && num[i] <= '9'; i++) pos = pos * 10 + (num[i] - '0');
    // The pos-th non-empty line (none left: 2).
    int line = 0;
    char *p = list;
    while (*p) {
        char *start = p;
        while (*p && *p != '\n' && *p != '\r') p++;
        size_t len = (size_t)(p - start);
        while (*p == '\n' || *p == '\r') p++;
        if (!len) continue;
        if (line++ == pos) {
            if (len >= sizeof next) return 0;
            for (size_t i = 0; i < len; i++) next[i] = start[i];
            next[len] = 0;
            char out[16];
            int k = 0, v = pos + 1;
            char d[12];
            int nd = 0;
            do d[nd++] = (char)('0' + v % 10); while ((v /= 10) && nd < 11);
            while (nd) out[k++] = d[--nd];
            out[k++] = '\n';
            f = open("/data/gm-port/chain/pos.txt", FBSD_O_WRONLY | FBSD_O_CREAT | FBSD_O_TRUNC, 0666);
            if (f < 0) return 0;
            write(f, out, (size_t)k);
            close(f);
            say_line("chain: next ", pos);
            sceKernelDebugOutText(0, next);
            sceKernelDebugOutText(0, "\n");
            int r = load_exec(next);
            say_line(r < 0 ? "chain: LoadExec refused it" : "chain: LoadExec took it, still running after 10 s", -9999);
            return r;
        }
    }
    say_line("chain: that was the last program", -9999);
    return 2;
}

// The head of a chain (the self-test, the program the loader starts) arms it: pos.txt = 1, so the
// end of the head starts the list's second program. Nobody else writes pos.txt but the chain's
// own steps, and after the last program pos.txt points past the list, where the chain is inert.
void gm_ps4_chain_arm(void) {
#ifdef GM_PS4_CHAIN
    int f = open("/data/gm-port/chain/list.txt", FBSD_O_RDONLY);
    if (f < 0) return;
    close(f);
    f = open("/data/gm-port/chain/pos.txt", FBSD_O_WRONLY | FBSD_O_CREAT | FBSD_O_TRUNC, 0666);
    if (f < 0) return;
    write(f, "1\n", 2);
    close(f);
    say_line("chain: armed (pos 1)", -9999);
#endif
}

// The chain is on only in ps4/rust's own links (link.sh and ld-ps4.sh compile compat with
// GM_PS4_CHAIN), so that another program built with compat (stage 2's kit link) never starts the
// programs of /data/gm-port/chain/ when it ends.
static int chain_next(void) {
#ifdef GM_PS4_CHAIN
    return chain_next_list();
#else
    return 0;
#endif
}

void _Exit(int code) {
    say_line("exit code ", code);
    if (chain_next() != 1) load_exec("exit");
    _exit(code);
}

// An overall time limit for a program of the chain, so that nothing needs a hand at the console:
// a thread that ends the program through _Exit (and so starts the chain's next one) after secs
// seconds. ps4_main.c starts it from /data/gm-port/NAME/limit.txt, the self-test's C entry with
// its own value.
extern int pthread_create(void **thread, const void *attr, void *(*fn)(void *), void *arg);

static void *limit_thread(void *arg) {
    long secs = (long)arg;
    for (long i = 0; i < secs * 10; i++) {
        struct timespec_fbsd d = {0, 100000000};
        nanosleep(&d, NULL);
    }
    say_line("time limit reached (s): ", secs);
    _Exit(124);
    return NULL;
}

int gm_ps4_time_limit(long secs) {
    void *th = NULL;
    if (secs <= 0) return 0;
    int r = pthread_create(&th, NULL, limit_thread, (void *)secs);
    say_line(r == 0 ? "time limit set (s): " : "time limit NOT set (s): ", secs);
    return r;
}

// abort (std's panic=abort ends here): the chain goes on if there is one, and its last program
// ends as by exit (run 4: an abort at the chain's end left the crash report dialog on screen);
// without a chain as musl's: the process ends by SIGABRT (the console's crash report).
void abort(void) {
    say_line("abort", -9999);
    int r = chain_next();
    if (r == 1) _exit(134);
    if (r == 2 && load_exec("exit") > 0) _exit(134);
    raise(6);
    _exit(127);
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

// fcntl over libkernel's _fcntl (a link-time name; libkernel's fcntl behaves the same: runs 3
// and 4). F_SETFL on a socket: the kernel's own answer (-1, the socket left blocking) is replaced
// by SO_NBIO's, as in ioctl above. The kernel has no F_DUPFD_CLOEXEC (FreeBSD 10; run 1: EINVAL),
// refuses F_DUPFD (EINVAL) and dup (EPERM) as well (runs 2, 3): a descriptor cannot be
// duplicated on the console, and such a call fails with the kernel's answer.
extern int _fcntl(int fd, int cmd, ...);
extern int dup(int fd);
#define FBSD_F_DUPFD 0
#define FBSD_F_DUPFD_CLOEXEC 17

int fcntl(int fd, int cmd, ...) {
    __builtin_va_list ap;
    __builtin_va_start(ap, cmd);
    long arg = __builtin_va_arg(ap, long);
    __builtin_va_end(ap);
    int r, e;
    if (cmd == FBSD_F_DUPFD_CLOEXEC) {
        r = _fcntl(fd, FBSD_F_DUPFD_CLOEXEC, arg);
        if (r < 0 && *__error() == FBSD_EINVAL) r = _fcntl(fd, FBSD_F_DUPFD, arg);
        if (r < 0 && *__error() == FBSD_EINVAL) r = dup(fd);
        if (r >= 0) _fcntl(r, FBSD_F_SETFD, FBSD_FD_CLOEXEC);
        return r;
    }
    r = _fcntl(fd, cmd, arg);
    e = r < 0 ? *__error() : 0;
    if (cmd == FBSD_F_SETFL && is_socket(fd)) {
        if (so_nbio(fd, (arg & FBSD_O_NONBLOCK) != 0) == 0) return 0;
    }
    if (r < 0) {
        log_failure("fcntl", fd, cmd, arg, e);
        *__error() = e;
    }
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
