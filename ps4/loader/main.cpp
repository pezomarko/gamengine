// The loader (docs/PS4.md 7): an installed package whose eboot starts another eboot, so that a new
// build reaches the console by FTP alone (ps4/upload.sh eboot.bin ADDRESS /data/gm-port/loader),
// and the loader's tile on the home screen starts it. sceSystemServiceLoadExec replaces this
// program with the other one in the same process: the loader's title id, sandbox and param.sfo
// stay. It returns only when it failed, so each try is logged and the next one made:
//   1. the path on the first line of /data/gm-port/loader/next.txt, when that file is there;
//   2. /data/gm-port/loader/eboot.bin;
//   3. /app0/fallback.bin, an eboot inside this package (a start within /app0, the way WinePS4's
//      launcher starts its program: known to work, so a failure of 1 and 2 is told apart from a
//      loader that does not run at all).
// The arguments are the lines of /data/gm-port/loader/args.txt (at most 15). The log is
// /data/gm-port/loader/loader.log (appended) and the kernel log, as "[gm-loader] ..." lines.
#include <sys/stat.h>
#include <cstdarg>
#include <cstdio>
#include <cstring>

extern "C" {
int sceSystemServiceLoadExec(const char* path, const char* const argv[]);
int sceKernelDebugOutText(int channel, const char* text);
}

namespace {

constexpr const char* kDir = "/data/gm-port/loader";

__attribute__((format(printf, 1, 2))) void say(const char* fmt, ...) {
    char line[700], klog[760];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(line, sizeof line, fmt, ap);
    va_end(ap);
    snprintf(klog, sizeof klog, "[gm-loader] %s\n", line);
    sceKernelDebugOutText(0, klog);
    if (FILE* f = fopen("/data/gm-port/loader/loader.log", "a")) {
        fprintf(f, "%s\n", line);
        fclose(f);
    }
}

// The first line of a file, without its line end; empty when there is none.
bool first_line(const char* path, char* out, size_t size) {
    FILE* f = fopen(path, "r");
    if (!f) return false;
    bool got = fgets(out, static_cast<int>(size), f) != nullptr;
    fclose(f);
    if (got) out[strcspn(out, "\r\n")] = 0;
    return got && out[0];
}

}  // namespace

int main() {
    mkdir("/data/gm-port", 0777);
    mkdir(kDir, 0777);
    say("loader 00.01 started");

    static char args[15][256];
    const char* argv[16] = {};
    int argc = 0;
    if (FILE* f = fopen("/data/gm-port/loader/args.txt", "r")) {
        while (argc < 15 && fgets(args[argc], sizeof args[argc], f)) {
            args[argc][strcspn(args[argc], "\r\n")] = 0;
            if (args[argc][0]) argv[argc] = args[argc], argc++;
        }
        fclose(f);
    }
    say("%d argument(s) from args.txt", argc);

    char next[512] = "";
    const char* tries[3];
    int count = 0;
    if (first_line("/data/gm-port/loader/next.txt", next, sizeof next)) tries[count++] = next;
    tries[count++] = "/data/gm-port/loader/eboot.bin";
    tries[count++] = "/app0/fallback.bin";

    for (int i = 0; i < count; i++) {
        struct stat st;
        if (stat(tries[i], &st) != 0) {
            say("%s: not there", tries[i]);
            continue;
        }
        say("%s: %lld bytes, starting", tries[i], static_cast<long long>(st.st_size));
        int r = sceSystemServiceLoadExec(tries[i], argc ? argv : nullptr);
        say("%s: did not start (0x%08x)", tries[i], static_cast<unsigned>(r));
    }
    say("nothing started; the loader ends");
    return 1;
}
