#!/usr/bin/env bash
# Links a Rust static library into an eboot with ps4-kit's CMake (ps4/gpu/README.md, "The kit link"):
# configures the CMake project in SRC_DIR (ps4/gpu/probe) with -DGM_RUST_LIB=LIB as stage 0's
# kit.sh configures the kit's own programs (ps4_cmake, NETFS off, ps4/cmake/kit-link-fixes.cmake),
# builds it with ninja, then checks the ELF as stage 1's link.sh does: no undefined weak symbols
# (they become imports no module exports), no input section the linker script does not place,
# every import exported by a needed module; and the thread-local segment as the console's loader
# takes it (ps4/rust/tls-check.sh, on the ELF and the signed eboot). Writes OUT_DIR/eboot.bin,
# OUT_DIR/NAME.elf, OUT_DIR/NAME.map (lld's link map: which archive member gave what), OUT_DIR/NAME.needed. Runs in the image.
#   ps4/gpu/kit-link.sh SRC_DIR TARGET LIB OUT_DIR [CMAKE ARGS...]
# LIB is a Rust static library, or a list of a Rust executable's inputs (NAME.txt, ld-kit.sh).
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
src="$1" target="$2" lib="$3" out="$4"
shift 4
b="/work/build/kit-$target"
mkdir -p "$out" "$b"
# shellcheck disable=SC1090
. "$HOME/ps4-kit/toolchain/env.sh"
ps4_cmake -S "$src" -B "$b" -G Ninja -DPS4_KIT_NETFS=OFF \
  -DCMAKE_PROJECT_INCLUDE=/src/ps4/cmake/kit-link-fixes.cmake -DGM_RUST_LIB="$lib" "$@" \
  >"$out/$target.configure.log"
free -g | sed -n 2p | awk '{ print "kit-link.sh: memory free " $4 " GB, available " $7 " GB before the link" }'
# Linked every time: the linker script (rewritten at each configure) and the Rust library are not
# dependencies ninja knows for the link step.
elf="$b/$target"
rm -f "$elf"
ninja -C "$b" -j"${JOBS:-12}" >"$out/$target.build.log" 2>&1 || { tail -40 "$out/$target.build.log" >&2; exit 1; }
cp "$b/$target.map" "$out/$target.map"
cp "$elf" "$out/$target.elf"
cp "$b/${target}_eboot/eboot.bin" "$out/eboot.bin"
# Orphans that matter are input sections the script does not name; the linker's own and debug
# sections are placed as in every OpenOrbis link, and so are those the kit's own programs leave
# to lld too (kit-test's ELF has them, in its read-only segment): C++ exception tables
# (.gcc_except_table, .gcc_except_table.NAME), libc++'s __lcxx_override, crti/crtn's .init/.fini.
grep -E "warning: .* is being placed in" "$out/$target.build.log" \
  | grep -v -E "<internal>:" \
  | grep -v -E "is being placed in '\.(comment|symtab|strtab|shstrtab|debug_[a-z_]+|note\.[A-Za-z.-]+)'\$" \
  | grep -v -E "is being placed in '(\.gcc_except_table(\..+)?|__lcxx_override|\.init|\.fini)'\$" \
  | sort -u > "$out/$target.orphans" || true
if [[ -s "$out/$target.orphans" ]]; then
  echo "kit-link.sh: sections the linker script does not place:" >&2
  head -20 "$out/$target.orphans" >&2
  exit 1
fi
weak="$(llvm-readelf --dyn-syms -W "$elf" | awk '$5 == "WEAK" && $7 == "UND" { print $8 }')"
if [[ -n "$weak" ]]; then
  echo "kit-link.sh: undefined weak symbols (they break the eboot): $weak" >&2
  exit 1
fi
# Stage 1's check of the thread-local segment: alignment 0x20 and a size that is a multiple of it in
# the ELF, at most 0x20 in the signed eboot (the console's loader refuses more; the kit's
# create-fself copies the ELF's value).
"$here/../rust/tls-check.sh" "$elf" "$b/${target}_eboot/eboot.bin"
llvm-readelf -d "$elf" | awk '/NEEDED/ { print $NF }' | tr -d '[]' > "$out/$target.needed"
llvm-readelf --dyn-syms -W "$elf" | awk '$7 == "UND" && $8 != "" { print $8 }' | sort -u > "$out/$target.imports"
# What create-fself checks, as a list (stage 0's kit.sh check): every imported name is exported by
# the stub of a module the ELF needs.
while read -r l; do llvm-nm -D --defined-only "$OPENORBIS/lib/$l" | awk '{ print $NF }'; done < "$out/$target.needed" \
  | sort -u > "$out/$target.exported"
missing="$(comm -23 "$out/$target.imports" "$out/$target.exported" | tr '\n' ' ')"
[[ -z "$missing" ]] || { echo "kit-link.sh: imports no needed module exports: $missing" >&2; exit 1; }
rm "$out/$target.exported"
llvm-readelf -lW "$b/${target}_eboot/$target.oelf" | sed -n '/Program Headers/,/^$/p' > "$out/$target.segments"
echo "kit-link.sh: $out/eboot.bin ($(stat -c %s "$out/eboot.bin") bytes; $(wc -l < "$out/$target.imports") imports from $(tr '\n' ' ' < "$out/$target.needed"))"
