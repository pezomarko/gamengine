#!/usr/bin/env bash
# A PS4 executable built by cargo (linked by ld-ps4.sh) to an eboot and a package: the checks of
# link.sh (no undefined weak symbols; the modules it needs), create-fself, package.sh.
# Runs in the image.
#   ps4/rust/eboot.sh ELF OUT_DIR TITLE_ID LABEL16 "TITLE" VERSION
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
elf="$1" out="$2"
shift 2
oo="${OO_PS4_TOOLCHAIN:-/opt/openorbis}"
mkdir -p "$out"
weak="$(llvm-readelf --dyn-syms -W "$elf" | awk '$5 == "WEAK" && $7 == "UND" { print $8 }')"
[[ -z "$weak" ]] || { echo "eboot.sh: undefined weak symbols (they break the eboot): $weak" >&2; exit 1; }
needed="$(llvm-readelf -d "$elf" | awk '/NEEDED/ { print $NF }' | tr -d '[]' | tr '\n' ' ')"
cp "$elf" "$out/program.elf"
"$oo/bin/linux/create-fself" -in="$out/program.elf" -out="$out/program.oelf" \
  --eboot "$out/eboot.bin" --paid 0x3800000000000011 > "$out/fself.log"
"$here/tls-check.sh" "$out/program.elf" "$out/eboot.bin"
echo "eboot.sh: $out/eboot.bin ($(stat -c %s "$out/eboot.bin") bytes; needs $needed)"
"$here/package.sh" "$out/eboot.bin" "$out" "$@"
