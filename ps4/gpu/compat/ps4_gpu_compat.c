// Functions the game's crates name that no console library defines, for a Rust executable linked
// with ps4-kit (ps4/gpu/README.md, "Rust executables"); stage 1's ps4/rust/compat/ps4_compat.c has
// the rest. Linked into every Rust executable of stage 2. Only libkernel is called, with FreeBSD's
// values written out (the headers' are partly Linux's).
//
// - __xuname: the libc crate's FreeBSD uname() calls it (FreeBSD's libc defines it; libkernel and
//   OpenOrbis' libc.a do not). Filled from the kernel's sysctl names, as FreeBSD's libc does.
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
