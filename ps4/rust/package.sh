#!/usr/bin/env bash
# Packages an eboot as an installable .pkg, the hello game's recipe (param.sfo, gp4, PkgTool):
# the eboot, OpenOrbis' right.sprx and its stub libc and libSceFios2 modules, a plain icon.
# Runs in the image. The package does not ask for the Pro's own mode.
#   ps4/rust/package.sh EBOOT OUT_DIR TITLE_ID LABEL16 "TITLE" VERSION
# e.g. package.sh out/eboot.bin out/pkg JRAK00002 GMSELFTEST000000 "gm selftest" 01.00
# writes OUT_DIR/IV0000-TITLE_ID_00-LABEL16.pkg.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
eboot="$1" out="$2" title_id="$3" label="$4" title="$5" version="$6"
oo="${OO_PS4_TOOLCHAIN:-/opt/openorbis}"
content_id="IV0000-${title_id}_00-${label}"
[[ ${#content_id} == 36 ]] || { echo "package.sh: content id $content_id is ${#content_id} characters, not 36" >&2; exit 2; }
tool="$oo/bin/linux"
stage="$out/stage"
rm -rf "$stage"
mkdir -p "$stage/sce_sys/about" "$stage/sce_module"
cp "$eboot" "$stage/eboot.bin"
cp "$oo/src/modules/right.sprx" "$stage/sce_sys/about/right.sprx"
cp "$oo/src/modules/libc.prx" "$oo/src/modules/libSceFios2.prx" "$stage/sce_module/"
python3 -I "$here/make-icon.py" "$stage/sce_sys/icon0.png" "$title"
cd "$stage"
sfo=sce_sys/param.sfo
"$tool/PkgTool.Core" sfo_new "$sfo"
set_sfo() { "$tool/PkgTool.Core" sfo_setentry "$sfo" "$1" --type "$2" --maxsize "$3" --value "$4"; }
set_sfo APP_TYPE Integer 4 1
set_sfo APP_VER Utf8 8 "$version"
set_sfo ATTRIBUTE Integer 4 0
set_sfo CATEGORY Utf8 4 gd
set_sfo CONTENT_ID Utf8 48 "$content_id"
set_sfo DOWNLOAD_DATA_SIZE Integer 4 0
set_sfo SYSTEM_VER Integer 4 0
set_sfo TITLE Utf8 128 "$title"
set_sfo TITLE_ID Utf8 12 "$title_id"
set_sfo VERSION Utf8 8 "$version"
"$tool/create-gp4" -out pkg.gp4 --content-id="$content_id" \
  --files "eboot.bin sce_sys/about/right.sprx sce_sys/param.sfo sce_sys/icon0.png sce_module/libc.prx sce_module/libSceFios2.prx"
"$tool/PkgTool.Core" pkg_build pkg.gp4 . > pkgtool.log
mv "$content_id.pkg" "../$content_id.pkg"
echo "package.sh: $out/$content_id.pkg ($(stat -c %s "../$content_id.pkg") bytes)"
