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
// - ALSA (snd_*): cpal's ALSA host is linked into gm-client (its sound device, sound/device.rs), and
//   the console has no ALSA. Every function fails as ALSA does on a machine without a sound card
//   (-ENODEV, no device opened), so cpal finds no device; the client's headless path never asks.
//   Stage 3 gives the client the console's own sound output. The list is what the gm-client link
//   left undefined (61 names, 2026-12-31), with alsa-sys 0.4.0's signatures.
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

// ---- ALSA: no sound card --------------------------------------------------------------------
#define GM_ALSA_FAIL(name) \
    int name(void) { return -FBSD_ENODEV; }
#define GM_ALSA_VOID(name) \
    void name(void) {}
#define GM_ALSA_MALLOC(name) \
    int name(void **ptr) {   \
        if (ptr) *ptr = NULL; \
        return -FBSD_ENOMEM; \
    }

// int-returning: the error a card that is not there gives.
GM_ALSA_FAIL(snd_config_update)
GM_ALSA_FAIL(snd_pcm_avail_delay)
GM_ALSA_FAIL(snd_pcm_close)
GM_ALSA_FAIL(snd_pcm_format_physical_width)
GM_ALSA_FAIL(snd_pcm_get_params)
GM_ALSA_FAIL(snd_pcm_hw_params)
GM_ALSA_FAIL(snd_pcm_hw_params_any)
GM_ALSA_FAIL(snd_pcm_hw_params_can_resume)
GM_ALSA_FAIL(snd_pcm_hw_params_current)
GM_ALSA_FAIL(snd_pcm_hw_params_get_buffer_size_max)
GM_ALSA_FAIL(snd_pcm_hw_params_get_channels_max)
GM_ALSA_FAIL(snd_pcm_hw_params_get_channels_min)
GM_ALSA_FAIL(snd_pcm_hw_params_get_period_size)
GM_ALSA_FAIL(snd_pcm_hw_params_get_period_size_max)
GM_ALSA_FAIL(snd_pcm_hw_params_get_period_size_min)
GM_ALSA_FAIL(snd_pcm_hw_params_get_rate_max)
GM_ALSA_FAIL(snd_pcm_hw_params_get_rate_min)
GM_ALSA_FAIL(snd_pcm_hw_params_set_access)
GM_ALSA_FAIL(snd_pcm_hw_params_set_buffer_size_near)
GM_ALSA_FAIL(snd_pcm_hw_params_set_channels)
GM_ALSA_FAIL(snd_pcm_hw_params_set_format)
GM_ALSA_FAIL(snd_pcm_hw_params_set_period_size_near)
GM_ALSA_FAIL(snd_pcm_hw_params_set_rate)
GM_ALSA_FAIL(snd_pcm_hw_params_supports_audio_ts_type)
GM_ALSA_FAIL(snd_pcm_hw_params_test_channels)
GM_ALSA_FAIL(snd_pcm_hw_params_test_format)
GM_ALSA_FAIL(snd_pcm_hw_params_test_rate)
GM_ALSA_FAIL(snd_pcm_info)
GM_ALSA_FAIL(snd_pcm_open)
GM_ALSA_FAIL(snd_pcm_pause)
GM_ALSA_FAIL(snd_pcm_poll_descriptors)
GM_ALSA_FAIL(snd_pcm_poll_descriptors_count)
GM_ALSA_FAIL(snd_pcm_poll_descriptors_revents)
GM_ALSA_FAIL(snd_pcm_prepare)
GM_ALSA_FAIL(snd_pcm_resume)
GM_ALSA_FAIL(snd_pcm_start)
GM_ALSA_FAIL(snd_pcm_status)
GM_ALSA_FAIL(snd_pcm_sw_params)
GM_ALSA_FAIL(snd_pcm_sw_params_current)
GM_ALSA_FAIL(snd_pcm_sw_params_set_avail_min)
GM_ALSA_FAIL(snd_pcm_sw_params_set_start_threshold)
GM_ALSA_FAIL(snd_pcm_sw_params_set_tstamp_mode)
GM_ALSA_FAIL(snd_pcm_sw_params_set_tstamp_type)
// (freeing ALSA's global configuration succeeds: there is none)
int snd_config_update_free_global(void) { return 0; }
// snd_pcm_sframes_t (long) results: the same error.
long snd_pcm_bytes_to_frames(void *pcm, long bytes) { (void)pcm; (void)bytes; return -FBSD_ENODEV; }
long snd_pcm_writei(void *pcm, const void *buffer, unsigned long size) {
    (void)pcm; (void)buffer; (void)size;
    return -FBSD_ENODEV;
}
// enum results: SND_PCM_STATE_DISCONNECTED (8), SND_PCM_STREAM_PLAYBACK (0).
int snd_pcm_state(void *pcm) { (void)pcm; return 8; }
int snd_pcm_status_get_state(const void *status) { (void)status; return 8; }
int snd_pcm_info_get_stream(const void *info) { (void)info; return 0; }
// the size of a status block, for a caller that makes one on its stack (never filled here)
size_t snd_pcm_status_sizeof(void) { return 256; }
// allocations: none made, the out pointer cleared
GM_ALSA_MALLOC(snd_pcm_hw_params_malloc)
GM_ALSA_MALLOC(snd_pcm_info_malloc)
GM_ALSA_MALLOC(snd_pcm_sw_params_malloc)
// nothing to do
GM_ALSA_VOID(snd_pcm_hw_params_copy)
GM_ALSA_VOID(snd_pcm_hw_params_free)
GM_ALSA_VOID(snd_pcm_info_free)
GM_ALSA_VOID(snd_pcm_status_get_audio_htstamp)
GM_ALSA_VOID(snd_pcm_status_get_htstamp)
GM_ALSA_VOID(snd_pcm_status_get_trigger_htstamp)
GM_ALSA_VOID(snd_pcm_status_set_audio_htstamp_config)
GM_ALSA_VOID(snd_pcm_sw_params_free)
