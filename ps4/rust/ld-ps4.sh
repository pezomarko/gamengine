#!/usr/bin/env bash
# The linker rustc calls for a Rust program built as a PS4 executable (cargo build of a bin; the
# target's linker flavor is gnu-lld, so the arguments are ld.lld's). It is link.sh's recipe:
# rustc's objects and rlibs, then compat, libkernel before libc.a, LLVM's libunwind and crt1.o,
# with OpenOrbis' link.x widened as in link.sh. Dropped from rustc's arguments: the libraries
# the libc crate names for FreeBSD (libc, libm, librt, libpthread, libutil, libexecinfo, libkvm,
# libmemstat, libprocstat, libdevstat, libunwind), which the console does not have or which
# come in the order below. With it comes compat/ps4_main.c, the main shim (--wrap=main): the
# program's folder /data/gm-port/NAME on the console holds its arguments and its output.
# The output is the ELF; ps4/rust/eboot.sh makes the eboot and the package from it.
# Set by build-game.sh: CARGO_TARGET_X86_64_SONY_PS4_LINKER=/src/ps4/rust/ld-ps4.sh
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
oo="${OO_PS4_TOOLCHAIN:-/opt/openorbis}"
gen=/work/build/ld-ps4
mkdir -p "$gen"
if [[ ! -f "$gen/link.x" || "$oo/link.x" -nt "$gen/link.x" || "$0" -nt "$gen/link.x" ]]; then
  sed -e 's/\*(\.data)$/*(.data .data.*)/' -e 's/\*(\.tdata);/*(.tdata .tdata.*);/' \
      -e 's/\*(\.tbss);/*(.tbss .tbss.*);/' -e 's/\*(\.init_array);/*(.init_array .init_array.*);/' \
      "$oo/link.x" > "$gen/link.x.new"
  mv "$gen/link.x.new" "$gen/link.x"
fi
if [[ ! -f "$gen/ps4_compat.o" || "$here/compat/ps4_compat.c" -nt "$gen/ps4_compat.o" ]]; then
  clang --target=x86_64-pc-freebsd12-elf -fPIC -funwind-tables -O2 -Wall -c \
    -isysroot "$oo" -isystem "$oo/include" "$here/compat/ps4_compat.c" -o "$gen/ps4_compat.o.new"
  mv "$gen/ps4_compat.o.new" "$gen/ps4_compat.o"
fi
args=()
out=""
while (($#)); do
  case "$1" in
    -lc|-lm|-lrt|-lpthread|-lutil|-lexecinfo|-lkvm|-lmemstat|-lprocstat|-ldevstat|-lunwind) ;;
    -o) out="$2"; args+=("$1" "$2"); shift ;;
    *) args+=("$1") ;;
  esac
  shift
done
[[ -n "$out" ]] || { echo "ld-ps4.sh: no -o" >&2; exit 2; }
# The main shim (compat/ps4_main.c), named after the program: deps/gm_bot-0123abcd -> gm-bot.
name="$(basename "$out")"
name="${name%-*}"
name="${name//_/-}"
clang --target=x86_64-pc-freebsd12-elf -fPIC -funwind-tables -O2 -Wall -c -DGM_PS4_NAME="\"$name\"" \
  -isysroot "$oo" -isystem "$oo/include" "$here/compat/ps4_main.c" -o "$out.main-shim.o"
[[ -f "$gen/libc-stubs.txt" ]] || python3 -I "$here/stubs.py" list "$oo/lib/libc.a" "$gen/libc-stubs.txt"
ld.lld "${args[@]}" --script "$gen/link.x" "$gen/ps4_compat.o" "$out.main-shim.o" --wrap=main \
  --why-extract="$out.why-extract" \
  -L"$oo/lib" -Bdynamic -lkernel -Bstatic -lc -lunwind "$oo/lib/crt1.o"
# What libc.a gave that is only an ENOSYS stub: listed for a verdict (README, "The link").
python3 -I "$here/stubs.py" check "$gen/libc-stubs.txt" "$out.why-extract" "$out" > "$out.stubs"
if [[ -s "$out.stubs" ]]; then
  echo "ld-ps4.sh: $(basename "$out") links these ENOSYS stubs of libc.a: $(tr '\n' ' ' < "$out.stubs")" >&2
fi
