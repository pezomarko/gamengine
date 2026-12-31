#!/usr/bin/env bash
# The thread-local segment of a PS4 program (linkscript.sh says why): in the ELF, alignment
# exactly 32 and a size that is a multiple of 32; in a signed eboot, alignment at most 32 (the
# console's loader refuses more: "alignment of segment N is 40. it must be less than 32").
#   ps4/rust/tls-check.sh ELF [EBOOT]
set -euo pipefail
python3 -I - "$@" <<'PY'
import struct, sys
def tls(path):
    b = open(path, "rb").read()
    off = b.find(b"\x7fELF")
    e = b[off:]
    phoff, = struct.unpack_from("<Q", e, 0x20)
    phentsize, phnum = struct.unpack_from("<HH", e, 0x36)
    for i in range(phnum):
        f = struct.unpack_from("<IIQQQQQQ", e, phoff + i * phentsize)
        if f[0] == 7:
            return f[6], f[7]
    return None
elf = tls(sys.argv[1])
if elf:
    memsz, align = elf
    if align != 32 or memsz % 32:
        sys.exit(f"tls-check.sh: {sys.argv[1]}: TLS segment of {memsz:#x} bytes, alignment {align:#x}: want alignment 0x20 and a multiple of 0x20")
    print(f"tls-check.sh: ELF TLS segment {memsz:#x} bytes, alignment {align:#x}")
if len(sys.argv) > 2:
    ebt = tls(sys.argv[2])
    if ebt and ebt[1] > 32:
        sys.exit(f"tls-check.sh: {sys.argv[2]}: TLS alignment {ebt[1]:#x} in the eboot, more than the loader takes (0x20)")
    if ebt:
        print(f"tls-check.sh: eboot TLS segment {ebt[0]:#x} bytes, alignment {ebt[1]:#x}")
PY
