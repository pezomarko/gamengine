#!/usr/bin/env bash
# Builds Rust code for the PS4 with stage 1's standard library and stage 2's wgpu-hal patch
# (ps4/gpu/README.md). As stage 1's ps4/rust/build-game.sh: the PS4's [patch.crates-io] changes
# what Cargo.lock records for the patched crates, so cargo runs in a copy of the checkout
# (/work/game, refreshed each time) and the checkout's own Cargo.lock is never written; the copy's
# lock may differ from the checkout's only in the patched crates' entries (checked after each
# run). Runs in the image:
#   ps4/gpu/run.sh /src/ps4/gpu/build.sh [--dir REL] [--cmd build|check|rustc] [CARGO ARGS...]
# --dir REL   the package in that folder of the checkout (ps4/gpu/probe), with its own Cargo.lock;
#             the target directory is then /work/build/<folder's name>, else /work/build/game.
# --cmd CMD   the cargo command (default build); always --release for the PS4 target.
# GM_PS4_TARGET_DIR names another target directory than /work/build/game (a build of another
# profile beside it: the client's fat-LTO one, ps4/client/build.sh).
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
rust="$(cd "$here/../rust" && pwd)"
game=/work/game
rel=.
cmd=build
while (($#)); do
  case "$1" in
    --dir) rel="$2"; shift 2 ;;
    --cmd) cmd="$2"; shift 2 ;;
    *) break ;;
  esac
done
mkdir -p "$game"
tar -C /src --exclude=./target --exclude=./.git --exclude='./ps4/rust/selftest/target' -cf - . | tar -C "$game" -xf -
"$rust/patches/apply.sh" > /dev/null
"$here/patches/apply.sh" > /dev/null

# C code of crates (ring) compiled for the console with the kit's C headers.
oo=/opt/pacbrew/ps4/openorbis
export CC_x86_64_sony_ps4=clang AR_x86_64_sony_ps4=llvm-ar
export CFLAGS_x86_64_sony_ps4="--target=x86_64-pc-freebsd12-elf -march=btver2 -fPIC -funwind-tables -isysroot $oo -isystem $HOME/ps4kit-build/sysroot/libc-overlay -isystem $oo/include"
CARGO_TARGET_DIR="${GM_PS4_TARGET_DIR:-/work/build/game}"
[[ "$rel" == . ]] || CARGO_TARGET_DIR="/work/build/$(basename "$rel")"
export CARGO_TARGET_DIR
# create-fself needs the symbol table: strip only the debug information.
export CARGO_PROFILE_RELEASE_STRIP=debuginfo
export __CARGO_TESTS_ONLY_SRC_ROOT=/work/src/library
[[ -n "${GM_PS4_LINKER:-}" ]] && export CARGO_TARGET_X86_64_SONY_PS4_LINKER="$GM_PS4_LINKER"
status=0
(cd "$game/$rel" && cargo "$cmd" --release -Zjson-target-spec -Zbuild-std=std,panic_abort \
  --target "$rust/targets/x86_64-sony-ps4.json" --config "$rust/cargo-ps4.toml" \
  --config "$here/cargo-gpu.toml" "$@") || status=$?
# The crates the PS4's patches replace (stage 1's and these): only their lock entries may differ.
patched=()
for p in /src/ps4/rust/patches/crates/*.patch /src/ps4/gpu/patches/crates/*.patch; do
  p="$(basename "$p")"
  patched+=("${p%.patch}")
done
python3 -I - "$game/$rel/Cargo.lock" "/src/$rel/Cargo.lock" "${patched[@]}" <<'EOF' || status=1
import sys, tomllib
a, b = (tomllib.load(open(p, "rb")) for p in sys.argv[1:3])
key = lambda p: (p["name"], p["version"])
pa = {key(p): p.get("source") for p in a["package"]}
pb = {key(p): p.get("source") for p in b["package"]}
diff = sorted(set(pa) ^ set(pb)) + sorted(k for k in set(pa) & set(pb) if pa[k] != pb[k])
allowed = {tuple(c.rsplit("-", 1)) for c in sys.argv[3:]}
bad = [d for d in diff if d not in allowed]
print(f"build.sh: the copy's Cargo.lock differs from the checkout's in {diff or 'nothing'}")
if bad:
    print(f"build.sh: not only the patched crates: {bad}", file=sys.stderr)
sys.exit(1 if bad else 0)
EOF
exit "$status"
