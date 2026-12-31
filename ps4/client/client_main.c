// The game's client's main shim on the PS4 (docs/PS4.md 9), linked in place of stage 1's
// ps4/rust/compat/ps4_main.c (ps4/gpu/ld-kit.sh: GM_PS4_MAIN_SHIM). OpenOrbis' crt1.o calls
// __wrap_main (--wrap=main), which, when the client's folder /data/gm-port/client exists (a build
// put there for stage 0's loader):
//   - runs a list of runs when the folder holds runs.txt and runs-next.txt names one of its lines:
//     each line is a run, "NAME EBOOT ARG ARG ..." (separated by spaces or tabs; no quoting;
//     empty lines and lines starting with '#' are skipped; at most 64 runs of 47 arguments).
//     This start is the run runs-next.txt names (0 is the first); the number is counted on
//     before the run begins, so a run that crashes is not run again at the next start. The run's
//     standard output and error go to runs/NAME.txt. When it ends (a return from main or exit(),
//     the watchdog's too: the kit's exit hook), the next run's EBOOT is started with LoadExec,
//     which reads its own line in turn; after the last the app closes as usual. So one start of
//     the loader runs every line, unattended. The first line's EBOOT is the one the loader starts
//     (its next.txt).
//   - otherwise, as stage 1's shim: started without arguments, takes them from args.txt (one a
//     line), and sends standard output and error to out.txt;
//   - sets GM_PS4_DIR to the folder (the client finds its assets there: install_root) and tries
//     chdir there (the kit's file layer keeps a working directory; paths in arguments may be
//     relative to the folder);
//   - profiles a run when profile.txt has a line "NAME DELAY SECONDS" for it: the kit's burst
//     profiler (every thread, ps4_profile_start) from DELAY seconds on for SECONDS, written to
//     kit/profiles/profile_N.txt (addresses symbolized against the run's ELF).
// The kit's own diagnostics of the client (its boot trace, crash.log, hang dumps, profiles) go to
// /data/gm-port/client/kit, not to the kit's shared /data/ps4-kit (ps4_diag_config_data_dir).
// Without the folder (the client installed as a package) nothing changes: the client then runs as
// a person's start, its log in /data/gamengine/client.log. Only libkernel, the kit's runtime and
// the C library (the kit's stdio) are called.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <time.h>

#define GM_DIR "/data/gm-port/client"

extern int __real_main(int argc, char **argv, char **envp);
extern int dup2(int from, int to);
extern int open(const char *path, int flags, ...);
extern int close(int fd);
extern int chdir(const char *path);
extern int setenv(const char *name, const char *value, int overwrite);
extern int nanosleep(const struct timespec *req, struct timespec *rem);
extern int sceKernelDebugOutText(int channel, const char *text, ...);
extern int sceSystemServiceLoadExec(const char *path, char *const argv[]);
extern void ps4_kit_set_exit_hook(void (*hook)(int status, void *caller));

#define FBSD_O_WRONLY 0x0001
#define FBSD_O_CREAT 0x0200
#define FBSD_O_TRUNC 0x0400

#define MOST_RUNS 64
#define MOST_ARGS 48

// The kit's diagnostics folder (runtime/ps4_kit_diag.h, "Configuration"), read before main. The kit
// makes its last folder; /data/gm-port/client is there for a loader run.
__attribute__((used)) const char ps4_diag_config_data_dir[] = GM_DIR "/kit";

extern void ps4_profile_set_enabled(int on);
extern _Bool ps4_profile_start(double seconds, const char *reason);
extern int pthread_create(void **thread, const void *attr, void *(*fn)(void *), void *arg);
extern int pthread_detach(void *thread);

static char text[32768];
static char *argv_run[MOST_ARGS + 1];
static char next_eboot[512];

static void say(const char *fmt, const char *a, const char *b) {
    char line[700];
    snprintf(line, sizeof line, "[gm-ps4] client: %s%s%s\n", fmt, a ? a : "", b ? b : "");
    sceKernelDebugOutText(0, line);
}

// A whole small file into `text`, zero-ended; its length, or -1.
static long read_all(const char *path, char *buf, size_t size) {
    FILE *f = fopen(path, "rb");
    if (!f) return -1;
    size_t n = fread(buf, 1, size - 1, f);
    fclose(f);
    buf[n] = 0;
    return (long)n;
}

static long read_number(const char *path) {
    char num[32];
    if (read_all(path, num, sizeof num) <= 0) return -1;
    return strtol(num, NULL, 10);
}

static void write_number(const char *path, long n) {
    FILE *f = fopen(path, "wb");
    if (!f) return;
    fprintf(f, "%ld\n", n);
    fclose(f);
}

// The lines of runs.txt that are runs, cut in place: lines[i] points at each.
static int run_lines(char **lines) {
    if (read_all(GM_DIR "/runs.txt", text, sizeof text) < 0) return 0;
    int count = 0;
    char *p = text;
    while (*p && count < MOST_RUNS) {
        char *line = p;
        while (*p && *p != '\n') p++;
        if (*p) *p++ = 0;
        size_t len = strlen(line);
        while (len && (line[len - 1] == '\r' || line[len - 1] == ' ' || line[len - 1] == '\t')) line[--len] = 0;
        while (*line == ' ' || *line == '\t') line++;
        if (*line && *line != '#') lines[count++] = line;
    }
    return count;
}

// A line's fields, cut in place.
static int fields(char *line, char **out, int most) {
    int n = 0;
    char *p = line;
    while (*p && n < most) {
        while (*p == ' ' || *p == '\t') p++;
        if (!*p) break;
        out[n++] = p;
        while (*p && *p != ' ' && *p != '\t') p++;
        if (*p) *p++ = 0;
    }
    return n;
}

// The kit's exit hook: the next run of the list, when there is one.
static void next_run(int status, void *caller) {
    (void)caller;
    if (!next_eboot[0]) return;
    char code[16];
    snprintf(code, sizeof code, "%d", status);
    say("the run ended with ", code, "; the next one starts");
    fflush(NULL);
    sceSystemServiceLoadExec(next_eboot, NULL);
    // The shell ends this process within moments: nothing else may run meanwhile (stage 1).
    for (int i = 0; i < 100; i++) {
        struct timespec ts = {0, 100000000};
        nanosleep(&ts, NULL);
    }
    say("the next run did not start: ", next_eboot, "");
}

// The burst profiler for this run (profile.txt): its delay and length, and the run's name.
static double profile_delay, profile_secs;
static char profile_name[64];

static void *profile_later(void *arg) {
    (void)arg;
    char line[160];
    snprintf(line, sizeof line, "profile: the run's threads sampled in %.1f s, for %.1f s", profile_delay, profile_secs);
    say(line, "", "");
    struct timespec ts = {(long)profile_delay, (long)((profile_delay - (long)profile_delay) * 1e9)};
    nanosleep(&ts, NULL);
    ps4_profile_set_enabled(1);
    if (!ps4_profile_start(profile_secs, profile_name)) say("profile: the kit refused to start one", "", "");
    return NULL;
}

// A line of profile.txt for the run `name`: the profiler is started on a thread of its own.
static void profile_if_asked(const char *name) {
    static char buf[2048];
    if (read_all(GM_DIR "/profile.txt", buf, sizeof buf) <= 0) return;
    char *p = buf;
    while (*p) {
        char *line = p;
        while (*p && *p != '\n') p++;
        if (*p) *p++ = 0;
        char *f[4];
        if (line[0] == '#' || fields(line, f, 3) != 3 || strcmp(f[0], name) != 0) continue;
        profile_delay = strtod(f[1], NULL);
        profile_secs = strtod(f[2], NULL);
        if (profile_secs <= 0 || profile_secs > 60 || profile_delay < 0 || profile_delay > 600) return;
        snprintf(profile_name, sizeof profile_name, "%s", name);
        void *t = NULL;
        if (pthread_create(&t, NULL, profile_later, NULL) == 0) pthread_detach(t);
        return;
    }
}

static void output_to(const char *path) {
    int out = open(path, FBSD_O_WRONLY | FBSD_O_CREAT | FBSD_O_TRUNC, 0666);
    if (out >= 0) {
        dup2(out, 1);
        dup2(out, 2);
        if (out > 2) close(out);
        say("output in ", path, "");
    } else {
        say("output nowhere: cannot open ", path, "");
    }
}

int __wrap_main(int argc, char **argv, char **envp) {
    struct stat st;
    if (stat(GM_DIR, &st) != 0) {
        say("no folder " GM_DIR, "", "");
        return __real_main(argc, argv, envp);
    }
    setenv("GM_PS4_DIR", GM_DIR, 1);
    if (chdir(GM_DIR) != 0) say("chdir refused", "", "");

    char *lines[MOST_RUNS];
    int runs = run_lines(lines);
    long at = read_number(GM_DIR "/runs-next.txt");
    if (runs > 0 && at >= 0 && at < runs) {
        write_number(GM_DIR "/runs-next.txt", at + 1);
        char *f[MOST_ARGS + 2];
        int n = fields(lines[at], f, MOST_ARGS + 1);
        mkdir(GM_DIR "/runs", 0777);
        char path[300];
        snprintf(path, sizeof path, GM_DIR "/runs/%s.txt", n > 0 ? f[0] : "run");
        output_to(path);
        char num[48];
        snprintf(num, sizeof num, "%ld of %d: ", at + 1, runs);
        say("run ", num, n > 0 ? f[0] : "?");
        int k = 0;
        argv_run[k++] = (argc > 0 && argv[0]) ? argv[0] : "gm-client";
        for (int i = 2; i < n && k < MOST_ARGS; i++) argv_run[k++] = f[i];
        argv_run[k] = NULL;
        if (n > 0) profile_if_asked(f[0]);
        if (at + 1 < runs) {
            char *g[3];
            char copy[600];
            snprintf(copy, sizeof copy, "%s", lines[at + 1]);
            if (fields(copy, g, 2) == 2) snprintf(next_eboot, sizeof next_eboot, "%s", g[1]);
            ps4_kit_set_exit_hook(next_run);
        }
        return __real_main(k, argv_run, envp);
    }

    output_to(GM_DIR "/out.txt");
    if (argc <= 1) {
        long n = read_all(GM_DIR "/args.txt", text, sizeof text);
        int k = 0;
        argv_run[k++] = (argc > 0 && argv[0]) ? argv[0] : "gm-client";
        char *p = text;
        while (n > 0 && *p && k < MOST_ARGS) {
            char *line = p;
            while (*p && *p != '\n') p++;
            if (*p) *p++ = 0;
            size_t len = strlen(line);
            while (len && (line[len - 1] == '\r' || line[len - 1] == ' ')) line[--len] = 0;
            if (len && line[0] != '#') argv_run[k++] = line;
        }
        argv_run[k] = NULL;
        say("arguments from ", n >= 0 ? GM_DIR "/args.txt" : "nowhere (no args.txt): a person's start", "");
        return __real_main(k, argv_run, envp);
    }
    return __real_main(argc, argv, envp);
}
