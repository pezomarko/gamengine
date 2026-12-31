#!/usr/bin/env bash
# Fails when a PS4 program's thread-local segment is not aligned to 64 bytes with a size that is
# a multiple of 64 (linkscript.sh says why: else the console's loader and lld put it at different
# places, console run 1).
#   ps4/rust/tls-check.sh ELF
set -euo pipefail
read -r memsz align < <(llvm-readelf -lW "$1" | awk '$1 == "TLS" { print $6, $8 }') || true
[[ -z "${memsz:-}" ]] && exit 0
if (( memsz % 64 != 0 || align % 64 != 0 )); then
  echo "tls-check.sh: $1: thread-local segment of $memsz bytes, alignment $align: not multiples of 64" >&2
  exit 1
fi
echo "tls-check.sh: thread-local segment $memsz bytes, alignment $align"
