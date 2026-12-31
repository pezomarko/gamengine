# PS4: the port's tools

Status: stage 3 of the PS4 port (branch `ps4/port`, 2026-12-31). This document says how the
port's scripts in `ps4/` are used: the build image, the pinned Vulkan kit and its driver, the
packages, putting them on the console, reading its logs, and the loader that shortens the loop.
What the kit is and why it was chosen is the port's plan (kept outside the repository); stage 5
turns this into the whole port's document.

## 1. What is where

| Place | What |
|---|---|
| `ps4/docker/` | the image `ps4kit`: its Dockerfile, the hashes of PacBrew's packages, the LLVM signing key |
| `ps4/kit.pin` | the kit's commit and the sources its scripts fetch (Mesa, libdrm, libc++) |
| `ps4/*.sh` | `image.sh`, `run.sh`, `kit.sh`, `fetch.sh` (build), `probe.sh`, `upload.sh`, `logs.sh` (console) |
| `ps4/cmake/kit-link-fixes.cmake` | three link flags the kit's CMake leaves out (section 3) |
| `ps4/loader/` | the loader's source (section 7) |
| `ps4/rust/` | stage 1: Rust's standard library for the console (its own `README.md`) |
| `ps4/gpu/` | stage 2: Rust linked by the kit's CMake, and wgpu on the kit's RADV (section 8, its own `README.md`) |
| `ps4/client/` | stage 3: the game's client on the console (section 9): its build, its main shim, the upload and fetch of its folder, the console probe, clippy for the PS4 target |
| `crates/gm-ps4/` | stage 3: the console's own libraries behind a safe face (section 9); empty on every other target |
| `~/ps4dev/gm-port/kit/` (`PS4_KIT_DIR`) | everything big: the kit's checkout `ps4-kit/`, its build tree `build/` (sysroot, Mesa), downloads `dl/`, packages `pkg/`, build logs `logs/`, fetched console logs `console-logs/` |

Nothing is installed on the host. The kit is third-party code: its scripts, and everything
built from it, run only inside the image, which mounts the kit folder and nothing else of the
home directory.

## 2. The build image

`ps4/image.sh` builds `ps4kit:1` from `ps4/docker/Dockerfile` (Ubuntu 24.04 by digest; clang,
lld and llvm 21.1.8 from apt.llvm.org by exact build; CMake 3.28, Ninja, glslang 15.1 from
Ubuntu; meson 1.9.1 with mako and PyYAML in `/opt/mesa-venv`; OpenOrbis from PacBrew at
`/opt/pacbrew/ps4/openorbis`, its packages checked by SHA-256). `ps4/run.sh CMD...` runs a
command in it as the calling user, with the kit folder at `/kit`, `ps4/` read-only at `/port`,
`~/ps4-kit` and `~/ps4kit-build` (the layout the kit's scripts assume) pointing into `/kit`, 12
cores and 32 GB at most, no capabilities, the default bridge network.

PacBrew's OpenOrbis, not the official release, because the kit is written against it: its
toolchain file includes PacBrew's `cmake/ps4.cmake`, which links with PacBrew's `ld.lld` 12 and
signs with `bin/create-fself`; the official v0.5.4 release has neither file nor that layout, and
its musl and `libSceLibcInternal` differ (PacBrew's is the stripped one without malloc).

Later stages add layers at the end of the Dockerfile (a pinned nightly Rust with `rust-src`).

## 3. The kit, pinned and built

`ps4/kit.sh [STEP...]` runs its steps in the image, all of them when none is named, each
logged to `logs/kit-STEP.log`; from an empty build tree, `ps4/image.sh && ps4/kit.sh` is the
whole build (the second takes under a minute). `KIT_TEST_VERSION=XX.YY` names the self-test's
version (default 00.01).

| Step | Does |
|---|---|
| `fetch` | the kit's checkout at `KIT_COMMIT`, refused if at another commit or changed; Mesa's tag as one commit, libdrm's tag, libc++'s release checked by SHA-256 |
| `sysroot` | the kit's `toolchain/build-libcxx.sh` (libc++ 21 and the libc overlay), `scripts/seed-build-tree.sh`, PacBrew's zlib into the sysroot |
| `mesa` | the kit's `gpu/build-mesa.sh`: Mesa 26.0.8 with the kit's 37 patches, RADV as static libraries |
| `kit-test` | the kit's `samples/kit-test/build.sh`: the self-test's package |
| `loader` | the loader's package (section 7) |
| `check` | each package read back: its entries and files, `param.sfo`, the eboot's segments, its imports |

The kit is not patched. What is set from outside instead:

- the SMB/NFS layer is off (`PS4_KIT_NETFS=OFF`: it needs libsmb2 and libnfs, which only a
  sysroot copied from another port's tree has);
- `ps4/cmake/kit-link-fixes.cmake`, included into every project (`CMAKE_PROJECT_INCLUDE`), adds
  `--undefined` for `getaddrinfo`, `statvfs` and `fstatvfs`: the kit wraps them, and without a
  caller of its own the C library's definition is never linked, so the name stays an import
  create-fself refuses ("missing module for symbol"); the kit's own rule for such wraps;
- the kit's scripts are committed without the executable bit, and one runs another by its path:
  `kit.sh fetch` sets the bit (the checkout's contents stay the pin's);
- the sources the scripts would fetch unpinned come from the pin; meson from the image.

Mesa's static libraries are thin archives (meson's default): they name the objects beside them
in `build/build/mesa`, so they are linked where they are, never copied alone.

## 4. Packages, and the PS4 Pro

A package is made by the kit's `scripts/make-pkg.sh`: `param.sfo` in its plain style, the
OpenOrbis sample's `sce_module` files, PkgTool's `pkg_build`. The console is a PS4 Pro
(CUH-7116B); the kit's driver describes the base console's GPU (Liverpool). So no package of the
port may set bit `0x800000` of `ATTRIBUTE` in `param.sfo` ("supports NEO mode"): without it a Pro
runs the program as a base PS4. `make-pkg.sh` writes `ATTRIBUTE = 0x2` (only "dialogs confirm
with Cross") unless `SFO_ATTRIBUTE` says otherwise; `kit.sh check` fails a package with the bit.

| Package | Title id | Name on the home screen | File |
|---|---|---|---|
| the kit's self-test | PKIT00001 | PS4 Kit Test | `pkg/PS4Kit-Test-v00.01.pkg` |
| the loader | GMLD00001 | gm-port loader | `pkg/IV0000-GMLD00001_00-GMLOADER00000000.pkg` |

## 5. On the console

Stage 0 ran these scripts against a stand-in FTP and kernel-log server only; the first run on
the console is gate 0's. GoldHEN must be loaded (it is lost at every full shutdown; rest mode
keeps it) and its FTP server on. `ps4/probe.sh ADDRESS` says whether the console answers, which
of GoldHEN's servers listen and what the port's folders hold. `ps4/upload.sh FILE ADDRESS [DIR
[NAME]]` puts a file there (default `/data/pkg`, its own name), reads it back and compares the
SHA-256, and looks again after 15 s. A package in `/data/pkg` is installed from Settings > Debug
Settings > Game > Package Installer. `ps4/logs.sh ADDRESS --prepare` makes, once per console,
the folders the programs write into but do not make themselves (`/data/Crema`, `/data/gm-port`).

## 6. Logs

`ps4/logs.sh ADDRESS [--klog SECONDS]` fetches into `console-logs/<date>_<time>/`: the kit's
files (`/data/ps4-kit`: the self-test's `kit-test.log`, `boot-trace.log`, `crash.log`,
`hang.log`), the driver's (`/data/Crema/gpu`: its patches write there whatever the app, when
`/data/Crema` exists), ours (`/data/gm-port`; programs there are listed, not fetched), and
listings of the system's `/data/sce_coredumps` and `/data/sce_logs`. With `--klog` it first
records GoldHEN's kernel log server (port 3232) for that long, the whole
stream in `klog-raw.txt` and our lines in `klog.txt`: start it, then start the program. A
`crash.log` is symbolized with the kit's `scripts/crashlog.sh` in the image.

## 7. The loader

The loader is a package installed once. Its eboot starts another eboot with
`sceSystemServiceLoadExec`, which replaces the program in the same process (the loader's title
id, sandbox and `param.sfo` stay), trying in order: the path in
`/data/gm-port/loader/next.txt`, `/data/gm-port/loader/eboot.bin`, and `/app0/fallback.bin`
(the self-test's eboot inside the package). Each try goes to `/data/gm-port/loader/loader.log`
and the kernel log. A new build then reaches the console by FTP alone:

```
ps4/upload.sh build/eboot.bin ADDRESS /data/gm-port/loader eboot.bin
```

and is started from the loader's tile. A start from `/data` is how the homebrew store's loader
starts its program; whether this console allows it is the loader's first test.

## 8. wgpu on the console

Stage 2 (`ps4/gpu/README.md`) links Rust static libraries with the kit's CMake
(`ps4/gpu/cmake/rust-kit.cmake`: the kit's runtime, RADV and presenter, stage 1's compat file, the
thread-local segment aligned to 32 as the console's loader wants it) in an image of its own (`ps4/gpu/image.sh`: `ps4kit:1` plus
stage 1's nightly). wgpu 30 is built for the kit's RADV with one patch to wgpu-hal, applied only by
the PS4 build's own cargo settings: the kit's `vkGetInstanceProcAddr` as the Vulkan entry, and the
kit's headless surface made from a DRM handle pair. The game's client builds for the console
unchanged and is linked the same way through rustc (`ps4/gpu/ld-kit.sh`); its headless path rendered
test_room on the console (2026-12-31). `ps4/upload.sh` sends an eboot without reading it back
(GoldHEN's FTP returns it unsigned) and checks its size in the listing instead.

## 9. The game's client on the console

Stage 3 (2026-12-31): `gm-client` runs on the console as on a PC, offline (CLIENT.md 2.2): its
window is the TV, the DualShock plays it, the console's keyboard on the screen types, the
console's output plays its sound, its files are kept under `/data/gamengine`.

**The console's libraries: `crates/gm-ps4`.** The pad (libScePad), the sound's output
(libSceAudioOut), the keyboard on the screen (libSceImeDialog and libSceCommonDialog), a USB
keyboard and mouse (libSceKeyboard, libSceMouse: their modules, internal 0x80000008 and public
0xA9, loaded at the first open), the system (libSceSystemService: its state, the confirm button; libSceUserService: the first
user) and the screen the kit's surface is made on (a DRM handle pair, section 8), each behind
a safe face; every `unsafe` of the port's Rust is there, each block with what makes it sound.
A workspace crate because the client depends on it (target-specific dependencies are in the
workspace's lock either way, and a path dependency inside the checkout is a member anyway);
the whole crate is `cfg(target_vendor = "sony")`, so the desktop and browser builds, their
clippy and tests compile an empty crate. The modules are linked against OpenOrbis's stubs
(`#[link(name = "ScePad")]`: `ps4/gpu/ld-kit.sh` passes rustc's `-lSce*` through to the kit's
link); the kit's runtime loads the pad's, the user service's, the audio output's and the system
service's before `main`; the keyboard dialog's (public id 0x96) and the common dialogs'
(internal 0x80000018) are loaded at their first use. The layouts (the pad's 120-byte state,
the dialog's 96-byte parameters) are the toolchain's headers', checked against shadPS4's.

**In the client** (all `cfg(target_vendor = "sony")`): `app/console.rs` (the loop and the window
in winit's place), `app/console_usb.rs` (a USB keyboard and mouse through `gm_ps4::usb`; the
usages' table and the strokes in `hid.rs`, tested on the desktop), `pad/ps4.rs` (the pad's
backend, the quit's hold, the typing hook),
`sound/device.rs`'s `console` (the output's thread), the paths (`settings::CONSOLE_HOME`,
`install_root`), Mesa's shader cache named first thing in `main`. `cpal` and `arboard` are not
in the console's build, so stage 2's ALSA stand-ins and its `alsa.pc` are gone.

**Building:**

```sh
ps4/client/build.sh           # without LTO (stage 2's profile): work/out/gm-client/eboot.bin
ps4/client/build.sh --lto     # the workspace's release profile (fat LTO): work/out/gm-client-lto/
ps4/client/build.sh --probe   # the console probe: work/out/gm-console-probe/
```

in the client's work folder (`~/ps4dev/gm-port/client/work`, mounted at `/work` in stage 2's
image), with the client's own main shim (`ps4/client/client_main.c`, in place of stage 1's) and
its folder `/data/gm-port/client`.

**On the console.** `ps4/client/push.sh ADDRESS LOCAL_DIR /data/gm-port/client` puts a folder
there (changed files only, sizes checked in the listings): the eboots, what the build ships
(`assets/built`, `assets/maps/built`, `assets/music/music.gmb`, `assets/textures/palette.lmp`:
what a run reads, 154 MB with three eboots), and for unattended runs a list. The loader's
`next.txt` names the eboot. The main shim:

- with `runs.txt` (`NAME EBOOT ARGUMENTS...` a line) and `runs-next.txt` (the next line's number,
  0 first) in the folder, runs that line: its output goes to `runs/NAME.txt`, the number is
  counted on before it runs, and its end (exit, or the watchdog's: `watchdog.txt`, seconds) starts
  the next line's eboot through the kit's exit hook. One start of the loader runs the list;
- else, started without arguments, takes them from `args.txt`, output in `out.txt`; with no
  `args.txt` it is a person's start (the title, CLIENT.md 2);
- names the folder in `GM_PS4_DIR`, where the client finds what the build ships.

After a run, `ps4/client/fetch.sh ADDRESS OUT_DIR [ELF]` fetches the client's folder (each
run's output, the pictures, the kit's diagnostics), `/data/gamengine` (settings, the log; the
caches listed), the driver's log and the system's crash listings, and symbolizes a `crash.log`.

The kit's own diagnostics of the client (its boot trace, `crash.log`, hang dumps) go to
`/data/gm-port/client/kit` (the shim names it), not to the kit's shared `/data/ps4-kit`; a line
`NAME DELAY SECONDS` of `profile.txt` there has the kit's burst profiler sample run NAME's
threads (`kit/profiles/profile_N.txt`, addresses against the run's ELF). Clippy for the PS4
target, which the desktop's and browser's never see: `ps4/client/clippy.sh` (in the image of
`ps4/client/image.sh`: stage 2's plus clippy).

**What gate 3 hand-tests** (2026-12-31, the port's plan): what the offline client has, played
with the DualShock: walking, looking (its speed and invert on the Controls page), jump, crouch,
sit, the menu and its screens with the pad's caps, the pad's pointer, quitting, the sound; and
typing through the console probe's keyboard dialog. Offline there is no fight and no text field:
fighting, the skills, the item bar and typing into the game's own fields are gate 4's, in a zone.

The console probe (`ps4/client/probe`, a line of the list) calls every function of `gm-ps4`
without the game: the system's state, the pad read for some seconds with the light bar and a
motor, a tone on the main output with the port's pacing measured, the keyboard's dialog up and
closed (or typed into by a person, with `--ime-secs N`).
