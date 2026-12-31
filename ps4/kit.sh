#!/usr/bin/env bash
# ps4-kit at its pin, built with its own scripts inside the PS4 image (docs/PS4.md 3). On the host
# it runs itself in the image (ps4/run.sh): the kit's scripts and all they build run only there.
#   ps4/kit.sh [STEP...]          the steps in order, default all of them:
#     fetch     the kit's checkout at the pin (ps4/kit.pin) in $PS4_KIT_DIR/ps4-kit, and the
#               pinned sources its scripts would otherwise fetch unpinned (Mesa's tag, libdrm,
#               libc++'s release) in $PS4_KIT_DIR/dl and build/src
#     sysroot   toolchain/build-libcxx.sh (which runs prepare-sysroot.sh: the libc overlay), then
#               scripts/seed-build-tree.sh, then PacBrew's zlib into the sysroot (Mesa's shader
#               cache; ps4_kit_link_mesa links it from there)
#     mesa      gpu/build-mesa.sh: RADV's static libraries in build/build/mesa
#     kit-test  samples/kit-test/build.sh, without the SMB/NFS layer (PS4_KIT_NETFS=OFF), the
#               package copied to $PS4_KIT_DIR/pkg
#     loader    the loader package (ps4/loader, docs/PS4.md 7): its eboot, with the kit-test's
#               eboot of KIT_TEST_VERSION inside as /app0/fallback.bin, to $PS4_KIT_DIR/pkg
#     check     the packages read back: their entries, param.sfo (no PS4 Pro mode), the eboots'
#               segments and the modules they import
# Environment: KIT_TEST_VERSION (00.01). Logs: $PS4_KIT_DIR/logs/kit-STEP.log.
set -euo pipefail
if [[ ! -e /.ps4kit-image ]]; then
  exec "$(dirname "$0")/run.sh" /port/kit.sh "$@"
fi
# shellcheck source=ps4/kit.pin
. /port/kit.pin
KIT="$HOME/ps4-kit"      # -> /kit/ps4-kit
PSB="$HOME/ps4kit-build" # -> /kit/build
DL=/kit/dl
LOGS=/kit/logs
VERSION="${KIT_TEST_VERSION:-00.01}"
PKG="/kit/pkg/PS4Kit-Test-v$VERSION.pkg"
LOADER_PKG=/kit/pkg/IV0000-GMLD00001_00-GMLOADER00000000.pkg
die() { echo "kit.sh: $*" >&2; exit 1; }
mkdir -p /kit/build # ~/ps4kit-build is a link to it: nothing can be made under a dangling link

step_fetch() {
  if [[ ! -d /kit/ps4-kit/.git ]]; then
    git clone -q --no-checkout "$KIT_REPO" /kit/ps4-kit
    git -C /kit/ps4-kit checkout -q --detach "$KIT_COMMIT"
  fi
  local head changes
  head="$(git -C "$KIT" rev-parse HEAD)"
  [[ "$head" == "$KIT_COMMIT" ]] || die "the kit's checkout is at $head, the pin is $KIT_COMMIT"
  # The kit's scripts are committed without the executable bit (mode 100644, written on Windows),
  # and build-libcxx.sh runs prepare-sysroot.sh by its path: "Permission denied". Their modes are
  # set here; the comparison with the pin looks at contents only.
  find -H "$KIT" -path "$KIT/.git" -prune -o \( -name '*.sh' -o -path "$KIT/toolchain/bin/*" -o -name '*.py' \) -type f \
    -exec chmod +x {} +
  changes="$(git -C "$KIT" -c core.fileMode=false status --porcelain --untracked-files=no)"
  [[ -z "$changes" ]] || die "the kit's checkout has changes the pin does not: $changes"
  echo "kit: $KIT_REPO at $head ($(git -C "$KIT" log -1 --format=%ci))"

  mkdir -p "$DL" "$PSB/src"
  if [[ ! -d "$DL/mesa.git" ]]; then
    git init -q --bare "$DL/mesa.git"
    git -C "$DL/mesa.git" fetch -q --depth 1 "$MESA_REPO" "refs/tags/$MESA_TAG:refs/tags/$MESA_TAG"
  fi
  [[ "$(git -C "$DL/mesa.git" rev-parse "$MESA_TAG^{commit}")" == "$MESA_COMMIT" ]] ||
    die "$DL/mesa.git: $MESA_TAG is not $MESA_COMMIT"
  echo "mesa: $MESA_TAG = $MESA_COMMIT (one commit, for gpu/build-mesa.sh's MESA_ORIGIN)"

  if [[ ! -d "$PSB/src/libdrm" ]]; then
    git clone -q --depth 1 --branch "$LIBDRM_TAG" "$LIBDRM_REPO" "$PSB/src/libdrm"
  fi
  [[ "$(git -C "$PSB/src/libdrm" rev-parse HEAD)" == "$LIBDRM_COMMIT" ]] ||
    die "$PSB/src/libdrm is not $LIBDRM_TAG ($LIBDRM_COMMIT)"
  echo "libdrm: $LIBDRM_TAG = $LIBDRM_COMMIT"

  local name="llvm-project-$LLVM_SRC_VERSION.src" tarball
  tarball="$DL/$name.tar.xz"
  if [[ ! -d "$DL/$name/libcxx" ]]; then
    [[ -f "$tarball" ]] || /port/fetch.sh \
      "https://github.com/llvm/llvm-project/releases/download/llvmorg-$LLVM_SRC_VERSION/$name.tar.xz" "$tarball"
    echo "$LLVM_SRC_SHA256  $tarball" | sha256sum -c --quiet || die "$tarball: wrong SHA-256"
    # the subtrees toolchain/build-libcxx.sh takes from a local LLVM tree
    tar -xJf "$tarball" -C "$DL" "$name/"{runtimes,libcxx,libcxxabi,libunwind,libc,cmake,llvm/cmake,llvm/utils/lit,llvm/utils/llvm-lit,third-party}
    rm -f "$tarball"
  fi
  echo "llvm: $name (sha256 $LLVM_SRC_SHA256), the runtimes' subtrees in $DL/$name"
}

step_sysroot() {
  mkdir -p "$PSB/src" "$PSB/build" "$PSB/out" "$PSB/logs" "$PSB/oelf" "$PSB/host-tools/bin"
  LLVM_VER="$LLVM_SRC_VERSION" LLVM_LOCAL_SRC="$DL/llvm-project-$LLVM_SRC_VERSION.src" \
    bash "$KIT/toolchain/build-libcxx.sh"
  bash "$KIT/scripts/seed-build-tree.sh"
  mkdir -p "$PSB/sysroot/include" "$PSB/sysroot/lib"
  install -m 644 "$OPENORBIS/usr/lib/libz.a" "$PSB/sysroot/lib/libz.a"
  install -m 644 "$OPENORBIS/usr/include/zlib.h" "$OPENORBIS/usr/include/zconf.h" "$PSB/sysroot/include/"
  echo "sysroot: libz.a from PacBrew's ps4-openorbis-zlib 1.3.1-2 (the zlib.h Mesa is compiled against)"
  ls -la "$PSB/sysroot/lib"
}

step_mesa() {
  # gpu/build-mesa.sh pip-installs the newest meson into this venv when it has none: the image's
  # pinned one instead
  [[ -e "$PSB/mesa-venv" ]] || ln -s /opt/mesa-venv "$PSB/mesa-venv"
  [[ "$(readlink -f "$PSB/mesa-venv")" == /opt/mesa-venv ]] || die "$PSB/mesa-venv is not the image's /opt/mesa-venv"
  MESA_ORIGIN="$DL/mesa.git" bash "$KIT/gpu/build-mesa.sh"
  local base
  base="$(git -C "$PSB/src/mesa" rev-parse "$MESA_TAG^{commit}")"
  [[ "$base" == "$MESA_COMMIT" ]] || die "build/src/mesa's $MESA_TAG is $base, not $MESA_COMMIT"
  echo "mesa: $(git -C "$PSB/src/mesa" rev-list --count "$MESA_TAG..HEAD") patches on $MESA_TAG, head $(git -C "$PSB/src/mesa" rev-parse --short HEAD)"
  find "$PSB/build/mesa/src" -name '*.a' -printf '%s %p\n' | sort -k2 | awk '{printf "%10.1f KiB  %s\n", $1 / 1024, $2}'
}

step_kit_test() {
  # shellcheck source=/dev/null
  . "$KIT/toolchain/env.sh"
  local b="$PSB/build/kit-test"
  # The kit's build.sh configures without options: the SMB/NFS layer stays off through the cache
  # (it would link libsmb2 and libnfs, which a sysroot built from source does not have), and so
  # does ps4/cmake/kit-link-fixes.cmake (link flags the kit leaves out, that case among them).
  ps4_cmake -S "$KIT/samples/kit-test" -B "$b" -G Ninja -DPS4_KIT_NETFS=OFF -DKIT_TEST_VERSION="$VERSION" \
    -DCMAKE_PROJECT_INCLUDE=/port/cmake/kit-link-fixes.cmake >/dev/null
  grep -qx 'PS4_KIT_NETFS:BOOL=OFF' "$b/CMakeCache.txt" || die "$b/CMakeCache.txt: PS4_KIT_NETFS is not OFF"
  KIT_TEST_VERSION="$VERSION" bash "$KIT/samples/kit-test/build.sh"
  mkdir -p /kit/pkg
  cp "$KIT/out/PS4Kit-Test-v$VERSION.pkg" "$PKG"
  cp "$PSB/oelf/kit-test-v$VERSION.elf" "$PSB/oelf/kit-test-v$VERSION.oelf" /kit/pkg/
  # the eboot alone, for the loader (as its fallback, or uploaded to /data to be started by it)
  cp "$PSB/build/kit-test/kit_test_eboot/eboot.bin" "/kit/pkg/kit-test-v$VERSION-eboot.bin"
  ls -la /kit/pkg
}

step_loader() {
  # shellcheck source=/dev/null
  . "$KIT/toolchain/env.sh"
  local b="$PSB/build/loader" stage="$PSB/build/loader/stage" made
  local fallback="/kit/pkg/kit-test-v$VERSION-eboot.bin"
  [[ -f "$fallback" ]] || die "no $fallback: run the kit-test step (same KIT_TEST_VERSION)"
  ps4_cmake -S /port/loader -B "$b" -G Ninja -DPS4_KIT_NETFS=OFF \
    -DCMAKE_PROJECT_INCLUDE=/port/cmake/kit-link-fixes.cmake >"$LOGS/loader-configure.log"
  ninja -C "$b" -j"$JOBS" >"$LOGS/loader-build.log" 2>&1 || { tail -30 "$LOGS/loader-build.log"; exit 1; }
  rm -rf "$stage"
  mkdir -p "$stage/sce_sys"
  cp "$b/gm_loader_eboot/eboot.bin" "$stage/eboot.bin"
  cp "$fallback" "$stage/fallback.bin"
  cp "$KIT/samples/kit-test/sce_sys/icon0.png" "$stage/sce_sys/"
  made="$(NO_RIGHT_SPRX=1 bash "$KIT/scripts/make-pkg.sh" "$stage" GMLD00001 "gm-port loader" 00.01 GMLOADER /kit/pkg | tail -1)"
  [[ "$made" == "$LOADER_PKG" ]] || die "make-pkg.sh made $made"
  cp "$b/gm_loader" /kit/pkg/gm-loader-v00.01.elf
  ls -la "$LOADER_PKG"
}

# param.sfo's entries, KEY=VALUE lines (integers in hex).
sfo_entries() {
  python3 -I - "$1" <<'EOF'
import struct, sys
d = open(sys.argv[1], "rb").read()
magic, version, keys, data, count = struct.unpack_from("<4sIIII", d, 0)
assert magic == b"\0PSF", "not a param.sfo"
for i in range(count):
    koff, fmt, length, maxlen, doff = struct.unpack_from("<HHIII", d, 20 + 16 * i)
    key = d[keys + koff:d.index(b"\0", keys + koff)].decode()
    raw = d[data + doff:data + doff + length]
    print(f"{key}=0x{struct.unpack('<I', raw)[0]:x}" if fmt == 0x404 else f"{key}={raw.rstrip(bytes(1)).decode()}")
EOF
}

# check_pkg PKG STAGE ELF OELF
check_pkg() {
  local tool="$OPENORBIS/bin/linux/PkgTool.Core" pkg="$1" stage="$2" elf="$3" oelf="$4" out attribute
  [[ -f "$pkg" ]] || die "no $pkg"
  echo "== $pkg: $(stat -c %s "$pkg") bytes, sha256 $(sha256sum "$pkg" | cut -d' ' -f1)"
  echo "== its hashes and signatures (pkg_validate: a fake package's signatures need keys nobody has)"
  "$tool" pkg_validate "$pkg"
  echo "== the package's entries"
  "$tool" pkg_listentries "$pkg"
  out="$(mktemp -d)"
  echo "== the files inside it (its PFS image, unpacked: what the console mounts as /app0)"
  "$tool" pkg_extract "$pkg" "$out/files" >/dev/null
  (cd "$out/files" && find . -type f -printf '%10s %p\n' | sort -k2)
  # param.sfo and icon0.png are entries of the package itself, not files of its image
  "$tool" pkg_extractentry "$pkg" "$(awk '$NF == "PARAM_SFO" { print $4 }' < <("$tool" pkg_listentries "$pkg"))" \
    "$out/param.sfo" >/dev/null
  "$tool" pkg_extractentry "$pkg" "$(awk '$NF == "ICON0_PNG" { print $4 }' < <("$tool" pkg_listentries "$pkg"))" \
    "$out/icon0.png" >/dev/null
  local f got
  for f in $(cd "$stage" && find . -type f ! -name pkg.gp4); do
    case "$f" in
      ./sce_sys/param.sfo) # pkg_build adds PUBTOOLINFO and PUBTOOLVER: the staged entries must all be there
        [[ -z "$(comm -23 <(sfo_entries "$stage/$f" | sort) <(sfo_entries "$out/param.sfo" | sort))" ]] ||
          die "the package's param.sfo lacks entries of the staged one"
        continue ;;
      ./sce_sys/icon0.png) got="$out/icon0.png" ;;
      *) got="$out/files/uroot/${f#./}" ;;
    esac
    cmp -s "$stage/$f" "$got" || die "$f in the package is not the staged one"
  done
  echo "every staged file is in the package, byte for byte ($(cd "$stage" && find . -type f ! -name pkg.gp4 | wc -l) files)"
  echo "== param.sfo (the package's own entry)"
  sfo_entries "$out/param.sfo" | tee "$out/sfo.txt"
  attribute="$(sed -n 's/^ATTRIBUTE=//p' "$out/sfo.txt")"
  (( (attribute & 0x800000) == 0 )) || die "ATTRIBUTE $attribute asks a PS4 Pro for its own mode (0x800000)"
  echo "ATTRIBUTE $attribute: bit 0x800000 (PS4 Pro mode) clear: a Pro runs it as a base PS4"
  ! grep -q '^ATTRIBUTE2=' "$out/sfo.txt" || echo "note: ATTRIBUTE2 is set: $(sed -n 's/^ATTRIBUTE2=//p' "$out/sfo.txt")"
  echo "== eboot: the segments of $oelf"
  llvm-readelf-21 -l -W "$oelf" | sed -n '/Program Headers/,/^$/p'
  echo "== the modules the ELF imports"
  llvm-readelf-21 -d -W "$elf" | grep -E 'NEEDED|SONAME' || true
  # what create-fself checks, as a list: every imported name some needed module's stub exports
  local libs l missing
  libs="$(llvm-readelf-21 -d -W "$elf" | sed -n 's/.*Shared library: \[\(.*\)\]/\1/p')"
  for l in $libs; do llvm-nm-21 -D --defined-only "$OPENORBIS/lib/$l" | awk '{ print $NF }'; done | sort -u >"$out/exported"
  llvm-readelf-21 --dyn-syms -W "$elf" | awk '$7 == "UND" && $8 != "" { print $8 }' | sort -u >"$out/imported"
  missing="$(comm -23 "$out/imported" "$out/exported" | tr '\n' ' ')"
  [[ -z "$missing" ]] || die "imports no needed module exports: $missing"
  echo "$(wc -l <"$out/imported") imported names, each exported by one of the needed modules"
  rm -rf "$out"
}

step_check() {
  local b="$PSB/build"
  check_pkg "$PKG" "$b/kit-test/stage" "$b/kit-test/kit_test" "$b/kit-test/kit_test_eboot/kit_test.oelf"
  if [[ -f "$LOADER_PKG" ]]; then
    check_pkg "$LOADER_PKG" "$b/loader/stage" "$b/loader/gm_loader" "$b/loader/gm_loader_eboot/gm_loader.oelf"
  fi
}

steps=("$@")
((${#steps[@]})) || steps=(fetch sysroot mesa kit-test loader check)
mkdir -p "$LOGS"
for s in "${steps[@]}"; do
  case "$s" in fetch | sysroot | mesa | kit-test | loader | check) ;; *) die "unknown step $s" ;; esac
done
for s in "${steps[@]}"; do
  start=$SECONDS
  echo "== kit.sh $s: $(date -u '+%F %T') UTC" | tee "$LOGS/kit-$s.log"
  "step_${s//-/_}" 2>&1 | tee -a "$LOGS/kit-$s.log"
  echo "== kit.sh $s: done in $((SECONDS - start)) s" | tee -a "$LOGS/kit-$s.log"
done
