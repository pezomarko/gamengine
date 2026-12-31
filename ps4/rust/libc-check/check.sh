#!/usr/bin/env bash
# The libc check (ps4/rust/README.md): every type, field and constant of spec.py measured twice,
# with OpenOrbis' C headers (clang for the PS4 target) and with the patched libc crate (rustc for
# the PS4 target), and compared. Both sides are compiled for the console; their tables are pure
# data, so each object is linked into a small PC program that prints it. Runs in the image:
#   ps4/rust/run.sh /src/ps4/rust/libc-check/check.sh [LIBC_VERSION...]   default 0.2.185 0.2.189
# Report: /work/out/libc-check/VERSION/report.txt. Exit 1 on a difference spec.KNOWN does not
# explain.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
rust="$(cd "$here/.." && pwd)"
oo="${OO_PS4_TOOLCHAIN:-/opt/openorbis}"
"$rust/patches/apply.sh" > /dev/null
versions=("$@")
((${#versions[@]})) || versions=(0.2.185 0.2.189)
status=0
for v in "${versions[@]}"; do
  out="/work/out/libc-check/$v"
  rm -rf "$out"
  mkdir -p "$out"
  python3 -I "$here/gen.py" gen "$out" "$v" "/work/src/crates/libc-$v"
  n="$(wc -l < "$out/names.txt")"

  clang --target=x86_64-pc-freebsd12-elf -fPIC -O0 -c -w -isysroot "$oo" -isystem "$oo/include" \
    "$out/layout.c" -o "$out/c.o"
  (cd "$out/rs" && __CARGO_TESTS_ONLY_SRC_ROOT=/work/src/library CARGO_TARGET_DIR="$out/rs/target" \
    cargo rustc --release --quiet -Zjson-target-spec -Zbuild-std=core \
      --target "$rust/targets/x86_64-sony-ps4.json" -- --emit=obj="$out/rs.o")

  cat > "$out/print.c" <<EOF
#include <stdio.h>
extern const long long gm_layout_c[];
extern const long long GM_LAYOUT_RS[];
int main(int argc, char **argv) {
    const long long *t = argv[1][0] == 'c' ? gm_layout_c : GM_LAYOUT_RS;
    for (int i = 0; i < $n; i++) printf("%lld\n", t[i]);
    return 0;
}
EOF
  clang -fuse-ld=lld -no-pie -O0 "$out/print.c" "$out/c.o" "$out/rs.o" -o "$out/print"
  "$out/print" c > "$out/c.txt"
  "$out/print" rs > "$out/rs.txt"
  python3 -I "$here/gen.py" compare "$out" > "$out/compare.txt" || status=1
  echo "check.sh: libc $v: $(sed -n 1p "$out/report.txt")"
done
exit "$status"
