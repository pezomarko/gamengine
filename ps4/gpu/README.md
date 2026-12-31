# wgpu on the PS4 (stage 2)

Stage 2 of the PS4 port (card TB-246): Rust linked by ps4-kit's CMake (the kit's runtime, its
allocator and wraps, RADV and its presenter on VideoOut), and wgpu 30's Vulkan backend on the kit's
RADV. It stands on stage 0 (`ps4/`, `docs/PS4.md`: the kit, its image, the loader) and stage 1
(`ps4/rust/`: the target, the patched standard library). The reasons behind each choice and every
console run are in the stage's notes (`~/ps4dev/gm-port/notes/stage-2.md` on the build PC); this
file says what is here and how to use it. Nothing here changes the desktop or browser build.

State (2026-12-31, console run "trip 1, start 4"): the probe ran on Josip's PS4 Pro (as a base PS4,
Boost Mode on) through stage 0's loader. Stage 1's self-test cases ran through the kit's runtime;
the wgpu triangle was presented on VideoOut at 59.2 frames a second, and its saved frame matches the
PC's to 1 of 255. The probe then started gm-client, which rendered test_room with its own renderer
and wrote the frame; against the same frame from the PC (lavapipe): PSNR 52.5 dB, one pixel off by
more than 8. The numbers and every run are in the stage's notes.

## What is where

| Path | What |
|---|---|
| `docker/Dockerfile`, `image.sh` | the image `gm-ps4-gpu:<nightly date>`: the kit's `ps4kit:1` plus stage 1's nightly (same rustup-init and checksum), `patch`, a host `cc` for build scripts, ALSA's headers for the PC client |
| `run.sh` | runs a command in it: this checkout read-only at `/src`, the work folder (`~/ps4dev/gm-port/gpu/work`) at `/work`, the kit's folder read-only at `/kit`; 12 cores, 24 GB |
| `patches/crates/*.patch`, `SHA256SUMS`, `patches/apply.sh` | the patched crates (wgpu-hal 30.0.1), made in `/work/gpu-src` |
| `cargo-gpu.toml` | the PS4 build's `[patch.crates-io]` for them, beside stage 1's `ps4/rust/cargo-ps4.toml` |
| `build.sh` | `cargo build` (or `check`) for the PS4 in a copy of the checkout, with stage 1's sources and these patches; the copy's lock may differ only in the patched crates |
| `build-host.sh` | the same code for the PC (`--locked`), for the comparisons |
| `cmake/rust-kit.cmake` | `ps4_gpu_rust_app(TARGET LIB)`: a Rust static library in a kit app (below) |
| `kit-link.sh` | configures and builds such a CMake project, then checks the ELF |
| `probe/` | the probe: stage 1's self-test cases through the kit's runtime, and a wgpu triangle on the TV with one frame saved; `probe-host` draws the same frame on the PC |
| `ld-kit.sh`, `exe/CMakeLists.txt` | a Rust executable (gm-client) linked by the kit's CMake: rustc's linker hands its inputs to the same CMake function |
| `compat/ps4_gpu_compat.c` | what the game's crates name that no console library has: `__xuname`; the watchdog of `watchdog.txt` |
| `fetch.sh` | after a run: stage 2's files on the console, the kit's logs and the driver's, a crash log symbolized |
| `compare.py` | two PPM frames compared: mean and largest differences, shares of pixels, PSNR, by tile, a difference picture |

## The wgpu-hal patch

`patches/crates/wgpu-hal-30.0.1.patch`, one file, everything behind
`cfg(target_vendor = "sony")`:

1. **The entry.** The console has no Vulkan loader to dlopen. ash gets the kit's
   `vkGetInstanceProcAddr` (`ps4kit_vk_get_instance_proc_addr()`, `gpu/ps4_vk_wsi.h`) as a static
   entry, so `wgpu::Instance::new` works unchanged.
2. **The surface.** wgpu-hal makes surfaces only from window-system handles, and its wrapper of a
   raw `VkSurfaceKHR` is private. On the console a `(RawWindowHandle::Drm, RawDisplayHandle::Drm)`
   pair (a plane of the display: what VideoOut is) makes the kit's `VK_EXT_headless_surface`, and
   the extension is asked for. A platform layer creates the surface with
   `SurfaceTargetUnsafe::RawHandle` and `DrmWindowHandle::new(0)` / `DrmDisplayHandle::new(-1)`.

Instance, adapter and device need nothing more: wgpu's own code is used for them. The kit's presenter does
the rest: 1920x1080, `Bgra8Unorm`/`Rgba8Unorm` with an sRGB view through `view_formats` (as the
client asks for it), binary semaphores dropped (one in-order queue), timeline ones kept.

## The kit link

`cmake/rust-kit.cmake`, included after `ps4-kit.cmake`, gives `ps4_gpu_rust_app(TARGET LIB)`:

- the kit's runtime, wraps and eboot (`ps4_kit_app`) with RADV and the presenter
  (`ps4_kit_link_mesa`);
- stage 1's `ps4/rust/compat/ps4_compat.c` as it is, with `getrandom` and `getentropy` (the kit
  defines its own, from the same sources) and `sceNetGetDnsInfo` (the kit's resolver asks
  libSceNet itself) renamed away at compile time;
- the kit's generated linker script with the thread-local segment aligned to exactly 32 and its
  size padded to 32 (`ps4/rust/linkscript.sh` says why: the console's loader rounds the block to 32
  and refuses an alignment above 32; the kit's signing tool copies the ELF's alignment into the
  eboot), rewritten after every configure;
- `--gc-sections` (std's members carry calls the console lacks), `--orphan-handling=warn`, a map.

`kit-link.sh` links every time (ninja does not see the linker script or the library change),
then fails on: an input section the script does not place (beyond those the kit's own
programs leave to lld: C++ exception tables, `__lcxx_override`, `.init`/`.fini`), an undefined weak
symbol, a thread-local segment the console's loader would misplace or refuse
(`ps4/rust/tls-check.sh` on the ELF and the signed eboot), an import no needed module's stub
exports.

## Rust executables (gm-client)

The game's client builds for the console unchanged: winit, arboard and cpal compile as FreeBSD.
rustc links it through `ld-kit.sh` (`GM_PS4_LINKER`): rustc's objects, rlibs and static libraries,
in its order, go to `exe/CMakeLists.txt`, which links them with `ps4_gpu_rust_app` as above plus
stage 1's main shim (`ps4/rust/compat/ps4_main.c`, `--wrap=main`: in `/data/gm-port/<GM_PS4_SHIM_NAME>`
it takes the arguments from `args.txt` and sends standard output and error to `out.txt`) and
`compat/ps4_gpu_compat.c`. FreeBSD's system libraries are left out (and any named in `GM_PS4_NO_LIBS`);
the console's own (`-lSce*`, the `gm-ps4` crate's) go to the kit's link. Since stage 3 the client is
built by `ps4/client/build.sh` (docs/PS4.md 9), with its own main shim; cpal (and with it ALSA and
the stand-ins stage 2 had for it) is not in the console's build.
The eboot and the checks' files land in `/work/out/<program>/`.

```sh
ps4/gpu/run.sh sh -c 'CARGO_PROFILE_RELEASE_LTO=off GM_PS4_LINKER=/src/ps4/gpu/ld-kit.sh \
    GM_PS4_SHIM_NAME=gpu/client /src/ps4/gpu/build.sh -p gm-client'
ps4/gpu/run.sh sh -c 'CARGO_PROFILE_RELEASE_LTO=off /src/ps4/gpu/build-host.sh -p gm-client'   # the PC's
```

The client's headless path (`--headless --screenshot`) is gate 2's: the same renderer, offscreen,
a PPM. On the console it reads its assets from `/data/gm-port/gpu/client/assets` (a test_room run
needs 11 files, 2.6 MB) and is started after the probe (`then =` in `probe.cfg`) or by the loader.

## Commands

```sh
ps4/gpu/image.sh                                        # once: the image (ps4kit:1 first)
ps4/gpu/run.sh /src/ps4/gpu/build.sh --dir ps4/gpu/probe --lib      # the probe's static library
ps4/gpu/run.sh /src/ps4/gpu/kit-link.sh /src/ps4/gpu/probe gm_gpu_probe \
    /work/build/probe/x86_64-sony-ps4/release/libgm_ps4_gpu_probe.a /work/out/probe
ps4/upload.sh ~/ps4dev/gm-port/gpu/work/out/probe/eboot.bin CONSOLE /data/gm-port/gpu/probe eboot.bin
ps4/gpu/run.sh /src/ps4/gpu/build-host.sh --dir ps4/gpu/probe --bin probe-host     # the PC side
~/ps4dev/gm-port/gpu/work/build/host-probe/release/probe-host triangle-pc.ppm --software
```

The probe is started through stage 0's loader (`/data/gm-port/loader/next.txt` names
`/data/gm-port/gpu/probe/eboot.bin`). It reads `/data/gm-port/gpu/probe.cfg` (`parts =
selftest,triangle`, `triangle_seconds`, `triangle_save_frame`, `present`, `selftest_skip`) and
`selftest.cfg` (stage 1's keys), and writes `probe.txt` (a line per step, as it happens, also
to the kernel log as `[gm-gpu] ...`), `selftest.txt` and `triangle.ppm` there. Every wait is bounded
and announced: GPU waits 10 s at most, the whole probe `probe_timeout` s (default 150; then every
thread's stack goes to `hang.txt`, `then` is started anyway or the program ends), so a hang never
needs a hand at the console. A Rust executable linked this way (gm-client) gets the same kind of
time limit from `ps4/gpu/compat/ps4_gpu_compat.c` when its folder holds `watchdog.txt` (seconds).
