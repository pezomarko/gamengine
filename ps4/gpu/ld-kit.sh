#!/usr/bin/env bash
# The linker rustc calls for a Rust executable linked by ps4-kit's CMake (ps4/gpu/README.md, "Rust
# executables"). Set by ps4/gpu/build.sh when GM_PS4_LINKER names it. rustc's arguments are ld.lld's
# (the target's linker flavor is gnu-lld); of them only the inputs are kept, in rustc's order:
# objects, rlibs, and the static libraries its crates name (-lNAME found in the -L folders). The
# libraries the libc crate names for FreeBSD (libc, libm, librt, libpthread, libutil, libexecinfo,
# libkvm, libmemstat, libprocstat, libdevstat) and libunwind come from the kit's own link line, as
# in stage 1's ld-ps4.sh; a library named in GM_PS4_NO_LIBS (space-separated) is left out, for a
# system library the console does not have (its functions must then be defined elsewhere or never
# be reached: --gc-sections). A library named Sce* is one of the console's system modules (the
# gm-ps4 crate's #[link(name = "ScePad")] and the like): it stays -lSceName, which the kit's link
# finds among OpenOrbis's stubs (lib/libSceName.so) and the eboot imports. The kit's flags replace
# rustc's. The list goes to a file, and
# kit-link.sh links it with ps4/gpu/exe/CMakeLists.txt (the kit's runtime, RADV, the presenter,
# stage 1's compat file and main shim). The ELF is copied to rustc's -o; the eboot, the link map
# and the checks' files go to /work/out/NAME (NAME: the program's name, gm_client-0a1b2c -> gm-client).
# Environment: GM_PS4_SHIM_NAME (the program's folder under /data/gm-port; default NAME),
# GM_PS4_OUT_DIR (instead of /work/out/NAME), GM_PS4_MAIN_SHIM (a main shim of the program's own in
# place of stage 1's: the client's, /src/ps4/client/client_main.c).
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
out=""
inputs=()
libdirs=()
libs=()
args=()
# rustc passes @FILE when the command line is long: one argument a line.
for a in "$@"; do
  if [[ "$a" == @* && -f "${a#@}" ]]; then
    while IFS= read -r line || [[ -n "$line" ]]; do args+=("$line"); done < "${a#@}"
  else
    args+=("$a")
  fi
done
set -- "${args[@]}"
while (($#)); do
  case "$1" in
    -o) out="$2"; shift ;;
    -L) libdirs+=("$2"); shift ;;
    -L*) libdirs+=("${1#-L}") ;;
    -l) libs+=("$2"); inputs+=("-l$2"); shift ;;
    -l*) libs+=("${1#-l}"); inputs+=("$1") ;;
    *.o|*.rlib|*.a) inputs+=("$1") ;;
  esac
  shift
done
[[ -n "$out" ]] || { echo "ld-kit.sh: no -o" >&2; exit 2; }
name="$(basename "$out")"
name="${name%-*}"
name="${name//_/-}"
target="${name//-/_}"
dir="${GM_PS4_OUT_DIR:-/work/out/$name}"
mkdir -p "$dir"
printf '%s\n' "${args[@]}" > "$dir/$target.rustc-args"
list="$dir/$target.txt"
: > "$list"
skip=" c m rt pthread util execinfo kvm memstat procstat devstat unwind gcc_s ${GM_PS4_NO_LIBS:-} "
for i in "${inputs[@]}"; do
  if [[ "$i" == -l* ]]; then
    l="${i#-l}"
    l="${l#static=}"
    [[ "$skip" == *" $l "* ]] && { echo "ld-kit.sh: -l$l left out" >&2; continue; }
    if [[ "$l" == Sce* ]]; then echo "-l$l" >> "$list"; continue; fi
    found=""
    for d in "${libdirs[@]}"; do
      if [[ "$l" == :* && -f "$d/${l#:}" ]]; then found="$d/${l#:}"; break; fi
      if [[ -f "$d/lib$l.a" ]]; then found="$d/lib$l.a"; break; fi
    done
    [[ -n "$found" ]] || { echo "ld-kit.sh: no static library for -l$l in the -L folders" >&2; exit 1; }
    echo "$found" >> "$list"
  else
    echo "$i" >> "$list"
  fi
done
shim=()
[[ -n "${GM_PS4_MAIN_SHIM:-}" ]] && shim=(-DGM_PS4_MAIN_SHIM="$GM_PS4_MAIN_SHIM")
"$here/kit-link.sh" /src/ps4/gpu/exe "$target" "$list" "$dir" \
  -DGM_EXE_TARGET="$target" -DGM_PS4_SHIM_NAME="${GM_PS4_SHIM_NAME:-$name}" "${shim[@]}" >&2
cp "$dir/$target.elf" "$out"
