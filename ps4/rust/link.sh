#!/usr/bin/env bash
# The final link of a Rust program for the PS4 (ps4/rust/README.md, "The link"), the hello game's
# recipe with four changes: the compat file is linked in, libkernel comes before libc.a, the
# linker script takes the sections Rust emits, and unused sections are dropped (--gc-sections:
# std's archive members carry functions whose system calls the console lacks, getpeereid for
# one; only what the program reaches is kept, and only that must resolve). Then the eboot.
# Runs in the image.
#   ps4/rust/link.sh OUT_DIR NAME INPUT...      INPUTs: objects and static libraries, in order
# Writes OUT_DIR/NAME.elf, OUT_DIR/eboot.bin and, for the review of what libc.a gave,
# OUT_DIR/NAME.why-extract (which archive member each symbol pulled in).
#
# libkernel first: for the 79 names that both libkernel and OpenOrbis' libc.a define, the
# linker then takes libkernel's, which speaks the kernel's FreeBSD ABI that the libc crate
# describes; libc.a's have musl's Linux numbering where it differs (sysconf's _SC_*, sigset
# functions) or are broken (lstat calls fstatat, a stub that returns ENOSYS). libc.a still
# gives what libkernel lacks (malloc, getaddrinfo, readdir, strings, ...).
#
# The linker script is OpenOrbis' link.x with the input patterns widened: Rust puts each
# static and each thread-local in a section of its own (.data.NAME, .tdata.NAME, .tbss.NAME),
# which link.x's `*(.data)`, `*(.tdata)`, `*(.tbss)` leave out as orphans.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
out="$1" name="$2"
shift 2
oo="${OO_PS4_TOOLCHAIN:-/opt/openorbis}"
mkdir -p "$out"

sed -e 's/\*(\.data)$/*(.data .data.*)/' \
    -e 's/\*(\.tdata);/*(.tdata .tdata.*);/' \
    -e 's/\*(\.tbss);/*(.tbss .tbss.*);/' \
    -e 's/\*(\.init_array);/*(.init_array .init_array.*);/' \
    "$oo/link.x" > "$out/link.x"
grep -q '\.tdata \.tdata\.\*' "$out/link.x" && grep -q '\.data \.data\.\*' "$out/link.x" \
  || { echo "link.sh: link.x not as expected; the widened patterns are missing" >&2; exit 1; }

clang --target=x86_64-pc-freebsd12-elf -fPIC -funwind-tables -O2 -Wall -c \
  -isysroot "$oo" -isystem "$oo/include" "$here/compat/ps4_compat.c" -o "$out/ps4_compat.o"

ld.lld -m elf_x86_64 -pie --script "$out/link.x" --eh-frame-hdr --gc-sections \
  --orphan-handling=warn --why-extract="$out/$name.why-extract" \
  -o "$out/$name.elf" "$@" "$out/ps4_compat.o" \
  -L"$oo/lib" -lkernel -lc -lunwind "$oo/lib/crt1.o" 2> "$out/$name.link-warnings" || {
    cat "$out/$name.link-warnings" >&2
    exit 1
  }
# Orphans that matter are input sections the script does not name; the linker's own (.dynsym,
# .rela.dyn, .plt, ...) are placed as in every OpenOrbis link.
grep -v -E "^ld.lld: warning: <internal>:" "$out/$name.link-warnings" | grep -v -E "is being placed in '\.(comment|symtab|strtab|shstrtab|debug_[a-z_]+|note\.[A-Za-z.-]+)'\$" \
  | grep -v '^$' > "$out/$name.orphans" || true
if [[ -s "$out/$name.orphans" ]]; then
  echo "link.sh: sections the linker script does not place:" >&2
  cat "$out/$name.orphans" >&2
  exit 1
fi

# Undefined weak symbols become imports that no module exports: create-fself rejects them.
weak="$(llvm-readelf --dyn-syms -W "$out/$name.elf" | awk '$5 == "WEAK" && $7 == "UND" { print $8 }')"
if [[ -n "$weak" ]]; then
  echo "link.sh: undefined weak symbols (they break the eboot): $weak" >&2
  exit 1
fi
llvm-readelf -d "$out/$name.elf" | awk '/NEEDED/ { print $NF }' | tr -d '[]' > "$out/$name.needed"
[[ -f /work/build/ld-ps4/libc-stubs.txt ]] || { mkdir -p /work/build/ld-ps4; python3 -I "$here/stubs.py" list "$oo/lib/libc.a" /work/build/ld-ps4/libc-stubs.txt; }
python3 -I "$here/stubs.py" check /work/build/ld-ps4/libc-stubs.txt "$out/$name.why-extract" "$out/$name.elf" > "$out/$name.stubs"
[[ -s "$out/$name.stubs" ]] && echo "link.sh: $name links these ENOSYS stubs of libc.a: $(tr '\n' ' ' < "$out/$name.stubs")"

"$oo/bin/linux/create-fself" -in="$out/$name.elf" -out="$out/$name.oelf" \
  --eboot "$out/eboot.bin" --paid 0x3800000000000011 > "$out/$name.fself.log"
echo "link.sh: $out/eboot.bin ($(stat -c %s "$out/eboot.bin") bytes; needs $(tr '\n' ' ' < "$out/$name.needed"))"
