// The PS4 entry of the self-test (ps4/rust/README.md): OpenOrbis' crt1.o calls main, which
// writes a few lines of its own before Rust runs (so that a program that dies before its first
// Rust line still says how far it got), checks C's thread-local storage, and calls the Rust
// static library. Only libkernel is called here, with FreeBSD's values written out.
#include <stddef.h>
#include <stdint.h>

extern int sceKernelDebugOutText(int channel, const char *text, ...);
extern int open(const char *path, int flags, ...);
extern long write(int fd, const void *buf, size_t n);
extern int close(int fd);
extern int mkdir(const char *path, int mode);
extern int pthread_create(void **thread, const void *attr, void *(*fn)(void *), void *arg);
extern int pthread_join(void *thread, void **value);
extern int gm_selftest_main(int argc, char **argv);

#define FBSD_O_WRONLY 0x0001
#define FBSD_O_APPEND 0x0008
#define FBSD_O_CREAT 0x0200
#define FBSD_O_TRUNC 0x0400

static const char *boot_path = "/data/gm-port/selftest-boot.txt";

static size_t len(const char *s) {
    size_t n = 0;
    while (s[n]) n++;
    return n;
}

static void boot(const char *line) {
    char buf[256] = "[gm-selftest] boot: ";
    size_t n = len(buf), m = len(line);
    if (m > sizeof buf - n - 2) m = sizeof buf - n - 2;
    for (size_t i = 0; i < m; i++) buf[n + i] = line[i];
    buf[n + m] = '\n';
    buf[n + m + 1] = 0;
    sceKernelDebugOutText(0, buf);
    int fd = open(boot_path, FBSD_O_WRONLY | FBSD_O_CREAT | FBSD_O_APPEND, 0666);
    if (fd >= 0) {
        write(fd, buf + 14, n + m + 1 - 14);
        close(fd);
    }
}

static void num(char *out, long v) {
    char tmp[24];
    int i = 0, neg = v < 0;
    unsigned long u = neg ? -(unsigned long)v : (unsigned long)v;
    do tmp[i++] = (char)('0' + u % 10); while ((u /= 10) && i < 22);
    if (neg) tmp[i++] = '-';
    while (i) *out++ = tmp[--i];
    *out = 0;
}

static __thread long tls_value = 42;

static void *tls_thread(void *arg) {
    (void)arg;
    long seen = tls_value;   // a new thread starts with the initial value
    tls_value = 1000;
    return (void *)seen;
}

extern int gm_ps4_time_limit(long secs);
extern void gm_ps4_chain_arm(void);

int main(int argc, char **argv) {
    // An overall limit (compat): the self-test ends after 15 minutes whatever hangs, so that a
    // chain of programs goes on without a hand at the console.
    gm_ps4_time_limit(900);
    // The self-test is the head of a chain when /data/gm-port/chain/list.txt exists (compat).
    gm_ps4_chain_arm();
    mkdir("/data/gm-port", 0777);
    int fd = open(boot_path, FBSD_O_WRONLY | FBSD_O_CREAT | FBSD_O_TRUNC, 0666);
    if (fd >= 0) close(fd);
    char line[96] = "C main reached, argc ";
    num(line + len(line), argc);
    boot(line);

    tls_value = 7;
    void *t = NULL, *seen = (void *)-1;
    int rc = pthread_create(&t, NULL, tls_thread, NULL);
    if (rc == 0) pthread_join(t, &seen);
    char l2[128] = "C TLS: main has ";
    num(l2 + len(l2), tls_value);
    char *p = l2 + len(l2);
    const char *mid = " (7 expected), a new thread saw ";
    for (size_t i = 0; mid[i]; i++) *p++ = mid[i];
    num(p, rc == 0 ? (long)seen : -1);
    p = l2 + len(l2);
    const char *end = (tls_value == 7 && (long)seen == 42) ? " (42 expected): PASS" : " (42 expected): FAIL";
    for (size_t i = 0; end[i]; i++) *p++ = end[i];
    *p = 0;
    boot(l2);

    boot("calling gm_selftest_main");
    int r = gm_selftest_main(argc, argv);
    char l3[64] = "gm_selftest_main returned ";
    num(l3 + len(l3), r);
    boot(l3);
    return r;
}
