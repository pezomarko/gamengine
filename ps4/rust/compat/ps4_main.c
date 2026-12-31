// The PS4's main shim for a Rust executable (ps4/rust/README.md, "Executables"). A program
// started from the home screen gets no arguments, its standard output goes nowhere one can
// read, and relative paths do not work (console run 1: after chdir a relative open did not find
// the file). ld-ps4.sh links this file with --wrap=main, so OpenOrbis' crt1.o calls __wrap_main,
// which, when the program's folder /data/gm-port/NAME exists:
//   - sends file descriptors 1 and 2 to /data/gm-port/NAME/out.txt (println!, eprintln!, panics;
//     std's patch 0006 mirrors them to the kernel log too);
//   - when started without arguments, takes them from /data/gm-port/NAME/args.txt, one per line
//     (empty lines and lines starting with '#' are skipped; at most 63 arguments, 16 KiB);
//   - sets GM_PS4_DIR to the folder, and tries chdir there (paths in arguments should still be
//     absolute);
// then calls the program's own main (rustc's, which runs std's runtime start). NAME is the
// program's name, given by ld-ps4.sh as GM_PS4_NAME. Without the folder nothing changes.
// Only libkernel and libc.a's setenv are called, with FreeBSD's values.
#include <stddef.h>

#ifndef GM_PS4_NAME
#error "GM_PS4_NAME must name the program"
#endif

extern int __real_main(int argc, char **argv, char **envp);
extern int open(const char *path, int flags, ...);
extern long read(int fd, void *buf, size_t n);
extern int close(int fd);
extern int dup2(int from, int to);
extern int chdir(const char *path);
extern int sceKernelDebugOutText(int channel, const char *text, ...);
extern int setenv(const char *name, const char *value, int overwrite);
extern int *__error(void);
extern int gm_ps4_time_limit(long secs);

#define FBSD_O_RDONLY 0x0000
#define FBSD_O_WRONLY 0x0001
#define FBSD_O_CREAT 0x0200
#define FBSD_O_TRUNC 0x0400
#define FBSD_O_DIRECTORY 0x00020000

static char dir[] = "/data/gm-port/" GM_PS4_NAME;
static char out_path[] = "/data/gm-port/" GM_PS4_NAME "/out.txt";
static char args_path[] = "/data/gm-port/" GM_PS4_NAME "/args.txt";
static char limit_path[] = "/data/gm-port/" GM_PS4_NAME "/limit.txt";
static char text[16384];
static char *args[64];

static void say(const char *a, const char *b) {
    char line[320];
    size_t n = 0;
    const char *parts[] = {"[gm-ps4] " GM_PS4_NAME ": ", a, b, "\n"};
    for (size_t p = 0; p < 4; p++)
        for (size_t i = 0; parts[p] && parts[p][i] && n < sizeof line - 1; i++) line[n++] = parts[p][i];
    line[n] = 0;
    sceKernelDebugOutText(0, line);
}

int __wrap_main(int argc, char **argv, char **envp) {
    int d = open(dir, FBSD_O_RDONLY | FBSD_O_DIRECTORY);
    if (d < 0) {
        say("no folder ", dir);
        return __real_main(argc, argv, envp);
    }
    close(d);
    setenv("GM_PS4_DIR", dir, 1);
    if (chdir(dir) != 0) {
        char num[16] = "chdir errno ";
        int e = *__error(), k = 12;
        if (e >= 100) num[k++] = (char)('0' + e / 100 % 10);
        if (e >= 10) num[k++] = (char)('0' + e / 10 % 10);
        num[k++] = (char)('0' + e % 10);
        num[k] = 0;
        say(num, "");
    }
    int out = open(out_path, FBSD_O_WRONLY | FBSD_O_CREAT | FBSD_O_TRUNC, 0666);
    if (out >= 0) {
        dup2(out, 1);
        dup2(out, 2);
        if (out > 2) close(out);
    }
    if (argc <= 1) {
        int f = open(args_path, FBSD_O_RDONLY);
        long n = 0;
        if (f >= 0) {
            long got;
            while (n < (long)sizeof text - 1 && (got = read(f, text + n, sizeof text - 1 - n)) > 0) n += got;
            close(f);
        }
        text[n] = 0;
        int k = 0;
        args[k++] = (argc > 0 && argv[0]) ? argv[0] : (char *)GM_PS4_NAME;
        char *p = text;
        while (*p && k < 63) {
            char *line = p;
            while (*p && *p != '\n') p++;
            if (*p) *p++ = 0;
            size_t len = 0;
            while (line[len]) len++;
            while (len && (line[len - 1] == '\r' || line[len - 1] == ' ')) line[--len] = 0;
            if (len && line[0] != '#') args[k++] = line;
        }
        args[k] = NULL;
        argc = k;
        argv = args;
        say("arguments from ", f >= 0 ? args_path : "nowhere (no args.txt)");
    }
    say("output in ", out >= 0 ? out_path : "nowhere (out.txt not opened)");
    // limit.txt: seconds after which the program is ended (compat's gm_ps4_time_limit).
    int lf = open(limit_path, FBSD_O_RDONLY);
    if (lf >= 0) {
        char num[24] = {0};
        long got = read(lf, num, sizeof num - 1), secs = 0;
        close(lf);
        for (long i = 0; i < got && num[i] >= '0' && num[i] <= '9'; i++) secs = secs * 10 + (num[i] - '0');
        gm_ps4_time_limit(secs);
    }
    return __real_main(argc, argv, envp);
}
