// Functions the game's crates name that no console library defines, for a Rust executable linked
// with ps4-kit (ps4/gpu/README.md, "Rust executables"); stage 1's ps4/rust/compat/ps4_compat.c has
// the rest. Linked into every Rust executable of stage 2. Only libkernel is called, with FreeBSD's
// values written out (the headers' are partly Linux's).
//
// - __xuname: the libc crate's FreeBSD uname() calls it (FreeBSD's libc defines it; libkernel and
//   OpenOrbis' libc.a do not). Filled from the kernel's sysctl names, as FreeBSD's libc does.
// - A watchdog for a program we cannot change (gm-client): when /data/gm-port/GM_PS4_NAME/watchdog.txt
//   holds a number of seconds, a thread started before main ends the program after that long: a
//   line to the kernel log and to standard error (out.txt), every thread's stack in hang.txt there
//   (the kit's thread dump: which wait it hangs in), then exit, which the kit turns into closing the
//   app. So a hang never needs a hand at the console. Without the file nothing happens.
// (Until stage 3 it also had 61 ALSA stand-ins, for cpal's ALSA host in the client: since then the
// client's sound on the console is the console's own output, and cpal is not in its build.)
#include <stddef.h>
#include <stdint.h>

extern int sysctl(const int *name, unsigned namelen, void *old, size_t *oldlen, const void *new_, size_t newlen);
extern int *__error(void);

#define FBSD_ENOMEM 12
#define FBSD_ENODEV 19
#define FBSD_CTL_KERN 1
#define FBSD_CTL_HW 6
#define FBSD_KERN_OSTYPE 1
#define FBSD_KERN_OSRELEASE 2
#define FBSD_KERN_VERSION 4
#define FBSD_KERN_HOSTNAME 10
#define FBSD_HW_MACHINE 1

// FreeBSD's struct utsname: five fields of namesize bytes each.
int __xuname(int namesize, void *namebuf) {
    static const int mibs[5][2] = {
        {FBSD_CTL_KERN, FBSD_KERN_OSTYPE},   {FBSD_CTL_KERN, FBSD_KERN_HOSTNAME},
        {FBSD_CTL_KERN, FBSD_KERN_OSRELEASE}, {FBSD_CTL_KERN, FBSD_KERN_VERSION},
        {FBSD_CTL_HW, FBSD_HW_MACHINE},
    };
    if (namesize <= 0 || !namebuf) return -1;
    char *out = namebuf;
    for (int i = 0; i < 5; i++) {
        char *field = out + (size_t)i * (size_t)namesize;
        size_t len = (size_t)namesize;
        if (sysctl(mibs[i], 2, field, &len, NULL, 0) != 0) len = 0;
        if (len >= (size_t)namesize) len = (size_t)namesize - 1;
        field[len] = 0;
        // (the kernel's version string ends with a newline; FreeBSD's uname takes it off)
        for (size_t k = 0; k < len; k++)
            if (field[k] == '\n') field[k] = ' ';
    }
    return 0;
}

// ---- the watchdog ----------------------------------------------------------------------------
#ifdef GM_PS4_NAME
struct gm_timespec {
    int64_t tv_sec;
    long tv_nsec;
};
extern int open(const char *path, int flags, ...);
extern long read(int fd, void *buf, size_t n);
extern long write(int fd, const void *buf, size_t n);
extern int close(int fd);
extern int nanosleep(const struct gm_timespec *req, struct gm_timespec *rem);
extern int pthread_create(void **thread, const void *attr, void *(*fn)(void *), void *arg);
extern int pthread_detach(void *thread);
extern int sceKernelDebugOutText(int channel, const char *text, ...);
extern void ps4_dump_thread_stacks(const char *path, const char *reason);
extern void exit(int code) __attribute__((noreturn));

static void gm_say(const char *line) {
    sceKernelDebugOutText(0, line);
    size_t n = 0;
    while (line[n]) n++;
    write(2, line, n);
}

static void *gm_watchdog(void *arg) {
    (void)arg;
    char text[32] = {0};
    int f = open("/data/gm-port/" GM_PS4_NAME "/watchdog.txt", 0 /* O_RDONLY */);
    if (f < 0) return NULL;
    long n = read(f, text, sizeof text - 1);
    close(f);
    long secs = 0;
    for (long i = 0; i < n && text[i] >= '0' && text[i] <= '9'; i++) secs = secs * 10 + (text[i] - '0');
    if (secs <= 0) return NULL;
    char line[160] = "[gm-ps4] " GM_PS4_NAME ": watchdog armed for ";
    size_t k = 0;
    while (line[k]) k++;
    char d[24];
    int nd = 0;
    long v = secs;
    do d[nd++] = (char)('0' + v % 10); while ((v /= 10) && nd < 22);
    while (nd) line[k++] = d[--nd];
    const char *tail = " s\n";
    for (int i = 0; tail[i]; i++) line[k++] = tail[i];
    line[k] = 0;
    gm_say(line);
    for (long s = 0; s < secs; s++) {
        struct gm_timespec one = {1, 0};
        nanosleep(&one, NULL);
    }
    gm_say("[gm-ps4] " GM_PS4_NAME ": watchdog: the time is up; every thread's stack in hang.txt, "
           "the program ends now\n");
    ps4_dump_thread_stacks("/data/gm-port/" GM_PS4_NAME "/hang.txt", "watchdog: the time given in watchdog.txt is up");
    exit(124);
}

// After the kit's own start (its crash log's constructor has priority 101).
__attribute__((constructor(60000))) static void gm_watchdog_start(void) {
    void *thread = NULL;
    if (pthread_create(&thread, NULL, gm_watchdog, NULL) == 0) pthread_detach(thread);
}
#endif
