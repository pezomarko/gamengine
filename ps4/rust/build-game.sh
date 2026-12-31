#!/usr/bin/env bash
# Builds crates of the game's workspace for the PS4 (ps4/rust/README.md). The PS4's
# [patch.crates-io] (cargo-ps4.toml) changes what Cargo.lock records for the patched crates, so
# the build runs in a copy of the checkout (/work/game, refreshed each time), and the
# checkout's own Cargo.lock is never written. The copy's lock may differ from the checkout's
# only in the patched crates' entries: checked after each build. Runs in the image:
#   ps4/rust/run.sh /src/ps4/rust/build-game.sh [--dir REL] [CARGO BUILD ARGS...]    e.g. -p gm-bot
# --dir REL builds the package in that folder of the checkout instead (ps4/rust/selftest2), with
# its own Cargo.lock; the target directory is then /work/build/<folder's name>.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
game=/work/game
rel=.
if [[ "${1:-}" == --dir ]]; then rel="$2"; shift 2; fi
mkdir -p "$game"
tar -C /src --exclude=./target --exclude=./.git --exclude='./ps4/rust/selftest/target' -cf - . | tar -C "$game" -xf -
"$here/patches/apply.sh" > /dev/null

# C code of crates (ring) compiled for the console with the toolchain's headers.
oo="${OO_PS4_TOOLCHAIN:-/opt/openorbis}"
export CC_x86_64_sony_ps4=clang AR_x86_64_sony_ps4=llvm-ar
export CFLAGS_x86_64_sony_ps4="--target=x86_64-pc-freebsd12-elf -march=btver2 -fPIC -funwind-tables -isysroot $oo -isystem $oo/include"
if [[ "$rel" == . ]]; then export CARGO_TARGET_DIR=/work/build/game; else export CARGO_TARGET_DIR="/work/build/$(basename "$rel")"; fi
# create-fself needs the symbol table: the game's release profile strips everything; the PS4's
# build strips only the debug information.
export CARGO_PROFILE_RELEASE_STRIP=debuginfo
# Executables are linked by ld-ps4.sh (link.sh's recipe), not by a bare ld.lld.
export CARGO_TARGET_X86_64_SONY_PS4_LINKER="$here/ld-ps4.sh"
# cargo does not know that an executable depends on the compat files and on ld-ps4.sh: when
# one of them changed since the last link, the linked programs are removed, so cargo links again.
stamp="$CARGO_TARGET_DIR/.ps4-link-stamp"
if [[ -f "$stamp" ]] && [[ -n "$(find "$here/compat" "$here/ld-ps4.sh" -newer "$stamp" -print -quit)" ]]; then
  find "$CARGO_TARGET_DIR/x86_64-sony-ps4/release" -maxdepth 2 -type f -perm -u+x ! -name '*.so' ! -name '*.sh' \
    \( -path '*/deps/*' -o -path '*/release/*' \) ! -path '*/build/*' -delete
fi
status=0
"$here/build.sh" "$game/$rel" "$@" || status=$?
((status)) || touch "$stamp"
python3 -I - "$game/$rel/Cargo.lock" "/src/$rel/Cargo.lock" <<'EOF' || status=1
import sys, tomllib
a, b = (tomllib.load(open(p, "rb")) for p in sys.argv[1:3])
key = lambda p: (p["name"], p["version"])
pa = {key(p): p.get("source") for p in a["package"]}
pb = {key(p): p.get("source") for p in b["package"]}
diff = sorted(set(pa) ^ set(pb)) + sorted(k for k in set(pa) & set(pb) if pa[k] != pb[k])
allowed = {("libc", "0.2.189"), ("libc", "0.2.185"), ("mio", "1.2.3"), ("tokio", "1.53.1")}
bad = [d for d in diff if d not in allowed]
print(f"build-game.sh: the copy's Cargo.lock differs from the checkout's in {diff or 'nothing'}")
sys.exit(1 if bad else 0)
EOF
exit "$status"
