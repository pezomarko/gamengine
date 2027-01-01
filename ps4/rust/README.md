# Rust's standard library on the PS4

Stage 1 of the PS4 port (card TB-245): Rust programs with `std` for a jailbroken PS4
(OpenOrbis toolchain, GoldHEN), built from a patch series against one pinned nightly. The
reasons behind each choice and every console run are in the stage's notes
(`~/ps4dev/gm-port/notes/stage-1.md` on the build PC); this file says what is here and how
to use it. Nothing here changes the desktop or browser build.

## What is where

| Path | What |
|---|---|
| `NIGHTLY` | the one nightly (`nightly-2026-05-22`, the last 1.97.0-nightly) |
| `docker/Dockerfile`, `image.sh` | the build image `gm-ps4-rust:<date>`: clang/lld 18, PkgTool's OpenSSL 1.1, rustup with the nightly and `rust-src` |
| `run.sh` | runs a command in the image as the caller, with this checkout at `/src`, the work folder (`~/ps4dev/gm-port/rust`) at `/work`, the OpenOrbis toolchain read-only at `/opt/openorbis`; 8 cores, 24 GB |
| `targets/x86_64-sony-ps4.json` | the target: `target_os = "freebsd"`, `target_vendor = "sony"`, Jaguar (`btver2`), panic abort, PIC |
| `patches/std/*.patch` | the standard library's patches, each with its reason at the top; one patch per file |
| `patches/crates/*.patch`, `SHA256SUMS` | patched crates (libc 0.2.185 for std, 0.2.189 for the game), made by `make-libc-patch.py` |
| `patches/apply.sh` | pristine `rust-src` + crates from crates.io (checksummed) + the patches = `/work/src` |
| `cargo-ps4.toml` | the PS4 build's own cargo settings (`[patch.crates-io]`), passed with `--config` |
| `build.sh` | `cargo build` of a crate for the PS4 with `-Z build-std` from `/work/src` |
| `compat/ps4_compat.c` | FreeBSD functions the console lacks or has as stubs: `arc4random_buf`, `getrandom`, `getentropy`, `socket` and `accept4` with FreeBSD's type flags, `pthread_setname_np`, `clock_nanosleep`, `sceNetGetDnsInfo` (loads libSceNet on the first name lookup) |
| `link.sh`, `package.sh`, `make-icon.py` | the final link (compat + libkernel before libc.a + a widened `link.x` + `--gc-sections`, checks for orphans and undefined weak symbols) and the `.pkg` |
| `ld-ps4.sh`, `compat/ps4_main.c`, `eboot.sh` | a Rust *executable* for the console: rustc links it through `ld-ps4.sh` (link.sh's recipe, the libc crate's FreeBSD `-l` flags dropped), with the main shim (`--wrap=main`): in `/data/gm-port/NAME/` it takes arguments from `args.txt`, sends fd 1 and 2 to `out.txt` and works in that folder; `eboot.sh` makes the eboot and package |
| `build-game.sh`, `build-host.sh` | crates of the game's tree for the console (in a copy of the checkout, `/work/game`, so the PS4 `[patch]` never rewrites the checkout's Cargo.lock; the copy's lock is checked to differ in the patched crates only) and for the PC (`/work/game-host`, `--locked`) |
| `stubs.py` | lists the ENOSYS stubs of libc.a a link took and the program's code refers to (printed by both links) |
| `console.sh` | the FTP steps: upload a package (read back and compared) or an eboot (size compared: GoldHEN hands eboots back unsigned), point stage 0's loader at an eboot (`next.txt`), fetch a results folder |
| `zone.sh` | gm-server on the PC for the console's bot (UDP 4433, certificate in the work folder) |
| `pc-bot.sh` | gm-bot on the PC as the console bot's opponent in that zone, until a given time |
| `selftest2/` | the second self-test: std's runtime start, ring, tokio (timers, TCP, UDP), QUIC through gm-net's transport; `--serve` is its PC side; `host.sh`, `serve.sh` |
| `libc-check/` | the libc crate measured against OpenOrbis' C headers, every difference explained (`spec.py`) |
| `selftest/` | the self-test of gate 1a: a Rust static library behind a C `main` (`c/main.c`), title JRAK00002; `host.sh` runs it on the PC; `pc-server.py` and `serve.sh` are its PC side |

## How the console is seen

As FreeBSD, so that every crate with a FreeBSD arm takes it unchanged, with
`target_vendor = "sony"` where the PS4 differs: its kernel is FreeBSD 9 based (FreeBSD 11 layouts
in libc, no `_umtx_time`, no `SOCK_CLOEXEC` in `socket`), its C library is OpenOrbis' musl
(`addrinfo`, `passwd` and getaddrinfo's constants in musl's shape), and some libc.a functions
are stubs returning ENOSYS (`getrandom`, `fstatat`, `unlinkat`, `accept4`, `readlink`, ...).

## Commands

```sh
ps4/rust/image.sh                                   # once: the image
ps4/rust/run.sh /src/ps4/rust/patches/apply.sh      # the patched sources in /work/src
ps4/rust/run.sh /src/ps4/rust/libc-check/check.sh   # the libc check (exit 0: all explained)
ps4/rust/run.sh /src/ps4/rust/selftest/host.sh      # the self-test on the PC (exit 0: no FAIL)
ps4/rust/run.sh /src/ps4/rust/selftest/build.sh     # /work/out/selftest/IV0000-JRAK00002_00-GMSELFTEST000000.pkg
ps4/rust/selftest/serve.sh start                    # the PC side: TCP 47101, UDP 47102
curl --disable-epsv --ftp-create-dirs -T PKG ftp://CONSOLE:2121/data/pkg/
```

For gate 1b:

```sh
ps4/rust/run.sh /src/ps4/rust/build-host.sh -p gm-server -p gm-bot   # the PC side
ps4/rust/zone.sh start                                               # the zone, UDP 4433
ps4/rust/pc-bot.sh start [SECS]                                      # an opponent there
ps4/rust/run.sh /src/ps4/rust/build-game.sh -p gm-bot                # gm-bot for the console
ps4/rust/run.sh /src/ps4/rust/eboot.sh /work/build/game/x86_64-sony-ps4/release/gm-bot \
    /work/out/gm-bot JRAK00004 GMBOT00000000000 "gm bot" 01.00
ps4/rust/run.sh /src/ps4/rust/build-game.sh --dir ps4/rust/selftest2  # selftest2, likewise
```

The bot on the console reads `/data/gm-port/gm-bot/args.txt` (one argument per line, e.g.
`--connect`, `192.168.1.20:4433`, `--cert`, `zone-cert.der`, `--map`, `arena.bsp`, `--bots`,
`1`, `--secs`, `600`) with `zone-cert.der` and `arena.bsp` next to it, and writes its report to
`out.txt` there.

On the console the self-test writes `/data/gm-port/selftest.txt` (one `PASS`, `FAIL`, `INFO`
or `SKIP` line per case, `[gm-selftest]` lines in the kernel log too) and
`/data/gm-port/selftest-boot.txt` (the C entry's lines). It reads `/data/gm-port/selftest.cfg`
(server address and ports, `skip`, `only`, `final_panic = main|thread|none`), so a second start
can run other cases without a new package.

## Changing a patch

Edit a copy of the pristine tree (`~/ps4dev/gm-port/rust/upstream`), then write the patch with
`patches/diff.sh PRISTINE WORKING OUT.patch FILE... < reason.txt`; for libc, change
`make-libc-patch.py` and run it on a pristine crate. Then `apply.sh` and build.
