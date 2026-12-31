# PS4: the port's tools

Status: stage 0 of the PS4 port (branch `ps4/port`, 2026-12-31). This document says how the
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
