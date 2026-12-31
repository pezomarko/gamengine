// The PS4 entry of stage 2's probe (ps4/gpu/README.md). Linked by ps4-kit's CMake: the kit's crt1
// calls main once the kit's runtime is up (its heap, its wraps, its crash handler). VideoOut is
// opened here first, on the main thread, as the kit asks (gpu/ps4_vk_wsi.h); then Rust runs.
// The return goes to the kit's exit wrap, which closes the app (LoadExec "exit").
extern void ps4_boot_trace(const char *stage);
extern int ps4kit_video_handle(void);
extern int gm_gpu_probe_main(void);

int main(void) {
    ps4_boot_trace("gm-gpu-probe: main");
    int video = ps4kit_video_handle();
    ps4_boot_trace(video >= 0 ? "gm-gpu-probe: VideoOut open" : "gm-gpu-probe: VideoOut did not open");
    int r = gm_gpu_probe_main();
    ps4_boot_trace("gm-gpu-probe: Rust returned");
    return r;
}
