#!/usr/bin/env bash
# Builds the self-test's package for the PS4, title JRAK00002 (ps4/rust/README.md). Runs in the
# image: ps4/rust/run.sh /src/ps4/rust/selftest/build.sh [VERSION]   (VERSION default 01.00)
# Out: /work/out/selftest/IV0000-JRAK00002_00-GMSELFTEST000000.pkg, the eboot and the link's
# side files next to it.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
rust="$(cd "$here/.." && pwd)"
oo="${OO_PS4_TOOLCHAIN:-/opt/openorbis}"
version="${1:-01.00}"
out=/work/out/selftest
mkdir -p "$out"
# Built in the copy of the checkout (build-game.sh), so that its Cargo.lock stays the PC's.
GM_SELFTEST_BUILD="$(date -u +%Y-%m-%dT%H:%MZ) ${version}" "$rust/build-game.sh" --dir ps4/rust/selftest --lib
lib=/work/build/selftest/x86_64-sony-ps4/release/libgm_ps4_selftest.a
clang --target=x86_64-pc-freebsd12-elf -fPIC -funwind-tables -O2 -Wall -c \
  -isysroot "$oo" -isystem "$oo/include" "$here/c/main.c" -o "$out/main.o"
"$rust/link.sh" "$out" selftest "$out/main.o" "$lib"
"$rust/package.sh" "$out/eboot.bin" "$out" JRAK00002 GMSELFTEST000000 "gm selftest" "$version"
