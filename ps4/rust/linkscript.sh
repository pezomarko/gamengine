#!/usr/bin/env bash
# Writes the linker script of every Rust program for the PS4 (link.sh, ld-ps4.sh): OpenOrbis'
# link.x with two changes.
# 1. The input patterns take the sections Rust emits: each static and each thread-local in a
#    section of its own (.data.NAME, .tdata.NAME, .tbss.NAME, .init_array.NAME), which link.x's
#    `*(.data)`, `*(.tdata)`, `*(.tbss)` leave out as orphans.
# 2. The thread-local segment is aligned to 32 bytes and its size padded to a multiple of 32.
#    OpenOrbis' create-fself writes 0x20 as the TLS alignment of every eboot, whatever the ELF
#    says, and the console's loader places the block with that alignment (round(size, 32) from
#    the thread pointer); lld places it with the ELF's. Console run 1: a block of 0x138 bytes
#    with alignment 8 came out 8 bytes off, so every initialised thread-local read its
#    neighbour's initial value (std's destructor list read a null pointer and faulted). With an
#    alignment of exactly 32 and a size a multiple of 32 they agree. More than 32 is refused by
#    the loader ("alignment of segment N is 40. it must be less than 32", stage 2 with PacBrew's
#    create-fself, which keeps the ELF's value). tls-check.sh checks the ELF and the eboot.
#   ps4/rust/linkscript.sh OUT_FILE
set -euo pipefail
oo="${OO_PS4_TOOLCHAIN:-/opt/openorbis}"
out="$1"
python3 -I - "$oo/link.x" "$out" <<'EOF'
import sys
src, dst = sys.argv[1], sys.argv[2]
t = open(src).read()
def sub(old, new):
    global t
    if t.count(old) != 1:
        sys.exit(f"linkscript.sh: {old!r} is not in {src} once")
    t = t.replace(old, new)
sub("*(.data)\n", "*(.data .data.*)\n")
sub("*(.init_array);", "*(.init_array .init_array.*);")
sub("\t.tls : {\n\t\t*(.tdata);\n\t\t*(.tbss);\n\t}",
    "\t.tls : ALIGN(32) {\n\t\t*(.tdata .tdata.*);\n\t\t*(.tbss .tbss.*);\n\t\t. = ALIGN(32);\n\t}")
open(dst + ".new", "w").write(t)
EOF
mv "$out.new" "$out"
