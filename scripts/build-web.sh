#!/usr/bin/env bash
# Build the browser client (docs/WEB.md 3.1) into target/web/: both builds of the .wasm with
# their wasm-bindgen glue, the page, its loader and the assets a browser fetches.
#   scripts/build-web.sh [--no-opt] [--config FILE]
# --config FILE copies FILE as config.json (where the hub is); the default names no hub and
# marks the site as a development one (links may then carry connect= and a login).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
OUT="$ROOT/target/web"
TOOLS="${WEB_TOOLS_DIR:-$ROOT/tools/web}"
OPT=1
CONFIG=""
while [[ $# -gt 0 ]]; do
  case "$1" in
    --no-opt) OPT=0 ;;
    --config) CONFIG="$2"; shift ;;
    *) echo "build-web: unknown argument $1"; exit 2 ;;
  esac
  shift
done
"$ROOT/scripts/fetch-web-tools.sh" >/dev/null
/usr/bin/grep -q wasm32-unknown-unknown < <(rustup target list --installed) || rustup target add wasm32-unknown-unknown

mkdir -p "$OUT/assets/maps" "$OUT/assets/textures"
build() { # name, cargo feature flags...
  local name="$1"; shift
  cargo build -p gm-client --target wasm32-unknown-unknown --profile web "$@"
  "$TOOLS/wasm-bindgen" --target web --no-typescript --out-dir "$OUT" --out-name "gm-client-$name" \
    "$ROOT/target/wasm32-unknown-unknown/web/gm-client.wasm"
  if [[ "$OPT" == 1 ]]; then
    "$TOOLS/wasm-opt" -Oz --enable-bulk-memory --enable-bulk-memory-opt --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals --enable-reference-types --enable-multivalue --enable-call-indirect-overlong -o "$OUT/gm-client-${name}_bg.wasm" "$OUT/gm-client-${name}_bg.wasm"
  fi
}
build webgpu
build webgl --features webgl

cp "$ROOT/web/boot.js" "$OUT/"
# The words (docs/WORDS.md 5.3): the wasm carries none; the page fetches this blob beside it
# and the client draws nothing before it has it. Under assets/, which every way of serving
# the page copies whole (scripts/dev/play.sh web, scripts/dev/cloud.sh deploy).
cargo run -q -p gm-tools --locked -- words build --out "$OUT/assets/words.en.gmw"
# The page's share of the game's data (WEB.md 5): its strings by key (page.en.json) and its
# two faces, cut to the characters the game's own faces draw (fonts/*.ttf).
cargo run -q -p gm-tools --locked -- web --out "$OUT/assets"
# The build's stamp (the wasm's and the loader's hash) on the script's URL, which boot.js
# carries to the module and the wasm: a browser that cached the last build fetches this one.
# The page itself is what a browser revalidates on every visit (WEB.md 2.5).
# The files the client fetches under the stamp itself (the content's manifest and atlas, the
# music's bank and streams, the recorded sounds) are in its hash too: a new manifest of another format, or a new
# bank, is a new stamp.
STAMP="$(cat "$OUT"/gm-client-*_bg.wasm "$OUT"/gm-client-*.js "$OUT/boot.js" "$OUT/assets/words.en.gmw" \
  "$OUT/assets/page.en.json" "$OUT"/assets/fonts/*.ttf "$ROOT/web/index.html" \
  "$ROOT/assets/built/content/manifest.gmc" "$ROOT/assets/built/content/ui.gma" \
  "$ROOT/assets/music/music.gmb" "$ROOT"/assets/built/music/*.gms \
  "$ROOT/assets/samples/samples.gsb" | sha256sum | cut -c1-12)"
sed -e "s|src=\"boot.js\"|src=\"boot.js?v=$STAMP\"|" -e "s|\(assets/fonts/[a-z-]*\.ttf\)|\1?v=$STAMP|" \
  "$ROOT/web/index.html" >"$OUT/index.html"
grep -q "boot.js?v=$STAMP" "$OUT/index.html" || { echo "web: index.html names no boot.js to stamp" >&2; exit 1; }
[[ "$(grep -c "assets/fonts/[a-z-]*\.ttf?v=$STAMP" "$OUT/index.html")" == 2 ]] || { echo "web: index.html names no two faces to stamp" >&2; exit 1; }
cp "$ROOT"/assets/maps/built/*.bsp "$ROOT"/assets/maps/built/*.lit "$OUT/assets/maps/"
cp "$ROOT/assets/textures/palette.lmp" "$OUT/assets/textures/"
# The lands (WORLD.md 8, "The land in a browser"): the lands a page is meant to name, served
# beside the maps as written, a file a tile; a page fetches its tiles one by one as the eye
# nears them. LANDS names them (space-separated; empty: none), `country` by default; one not
# built under target/land is built there first (lands are not committed). Nothing else under
# target/land reaches the site (review RV7, finding 10: every trial land did, 69 MB).
# A land built before its inputs changed is not this tree's: its manifest's FNV-1a 64 is held
# to the first line of its pin (`land <hash>`), and it is built again when they differ (review
# RV9: a stale country was published, which a zone would refuse as another build).
land_pin() { # name: the pin file of the land of that name
  case "$1" in
    pair) echo "$ROOT/assets/land/pair/pin.txt" ;;
    first) echo "$ROOT/assets/land/valley/pin.txt" ;;
    country) echo "$ROOT/assets/land/six/pin.txt" ;;
    lake) echo "$ROOT/assets/land/six/pin-lake.txt" ;;
  esac
}
fnv() { python3 -I -c 'import sys
h = 0xcbf29ce484222325
for b in open(sys.argv[1], "rb").read():
    h = ((h ^ b) * 0x100000001b3) & 0xFFFFFFFFFFFFFFFF
print("0x%016x" % h)' "$1"; }
rm -rf "$OUT/assets/lands"
for name in ${LANDS-country}; do
  dir="$ROOT/target/land/$name"
  pin="$(land_pin "$name")"
  # (Each read only where its file is: under `set -e` an assignment of `$([[ -f ... ]] && ...)`
  # whose file is missing ended the script, silently, with 1, where a missing land is to be
  # built: 2026-12-27.)
  want=""; have=""
  if [[ -n "$pin" && -f "$pin" ]]; then want="$(sed -n 's/^land \(0x[0-9a-f]*\)$/\1/p' "$pin" | head -1)"; fi
  if [[ -f "$dir/land.gmlm" ]]; then have="$(fnv "$dir/land.gmlm")"; fi
  if [[ -z "$have" || ( -n "$want" && "$have" != "$want" ) ]]; then
    if [[ -n "$have" ]]; then why="is $have and its pin says $want"; else why="is not built"; fi
    echo "web: land $name $why: building it into target/land/$name"
    rm -rf "$dir"
    cargo run -q --release -p gm-tools --locked -- land build "$name" --out "$dir" > /dev/null
  fi
  mkdir -p "$OUT/assets/lands/$name"
  cp -r "$dir/land.gmlm" "$dir/tiles" "$OUT/assets/lands/$name/"
  if [[ -d "$dir/pieces" ]]; then cp -r "$dir/pieces" "$OUT/assets/lands/$name/"; fi
  echo "web: land $name files=$(find "$OUT/assets/lands/$name" -type f | wc -l) bytes=$(du -sb "$OUT/assets/lands/$name" | cut -f1)"
done
# The content bundle (CONTENT.md 6): the manifest and the atlas are fetched at start, the
# props when first seen.
# The whole bundle, and nothing older: the browser fetches every file the manifest names
# (the props, the armour overlays, the official avatars) from this copy and drops one
# whose bytes are not the manifest's hash, so a stale armour/ left beside a fresh manifest
# cost the legs under the trousers (2026-10-14).
rm -rf "$OUT/assets/built/content"
mkdir -p "$OUT/assets/built"
cp -r "$ROOT/assets/built/content" "$OUT/assets/built/content"
if ls "$ROOT"/assets/built/content/avatars/*.gmm >/dev/null 2>&1; then
  mkdir -p "$OUT/assets/built/content/avatars"
  cp "$ROOT"/assets/built/content/avatars/*.gmm "$OUT/assets/built/content/avatars/"
fi
# The armour overlays (CONTENT.md 3.3), fetched like props when an armour is first worn.
if ls "$ROOT"/assets/built/content/armour/*.gmm >/dev/null 2>&1; then
  mkdir -p "$OUT/assets/built/content/armour"
  cp "$ROOT"/assets/built/content/armour/*.gmm "$OUT/assets/built/content/armour/"
fi
# The scenery's files by name (WORLD.md 8, "The land in a browser"): a land's trees fetch the
# models of its list, and their crowns, from what this names, and ask for nothing else.
if [[ -d "$OUT/assets/built/content/world/scenery" ]]; then
  (cd "$OUT/assets/built/content/world/scenery" && ls -1 | grep -v '^files\.txt$' > files.txt)
fi
# The music (WEB.md 4.2, MUSIC.md 15): the bank and the pieces' streams, fetched once behind
# a first session's files. A site without them plays without music.
mkdir -p "$OUT/assets/music" "$OUT/assets/built/music"
cp "$ROOT/assets/music/music.gmb" "$OUT/assets/music/"
cp "$ROOT"/assets/built/music/*.gms "$OUT/assets/built/music/"
# The recorded sounds (SOUND.md 2.3), fetched the same way, from the first frame in a zone. A
# site without them plays the patches.
mkdir -p "$OUT/assets/samples"
cp "$ROOT/assets/samples/samples.gsb" "$OUT/assets/samples/"
if [[ -n "$CONFIG" ]]; then
  cp "$CONFIG" "$OUT/config.json"
elif [[ ! -f "$OUT/config.json" ]]; then
  echo '{"hub": null, "hub_cert_sha256": null, "dev": true}' > "$OUT/config.json"
fi

size() { stat -c %s "$1"; }
packed() { if command -v brotli >/dev/null 2>&1; then brotli -q 11 -c "$1" | wc -c; else gzip -9 -c "$1" | wc -c; fi; }
PACKER=$(command -v brotli >/dev/null 2>&1 && echo brotli || echo gzip)
for name in webgpu webgl; do
  echo "web: gm-client-$name wasm_bytes=$(size "$OUT/gm-client-${name}_bg.wasm") wasm_${PACKER}_bytes=$(packed "$OUT/gm-client-${name}_bg.wasm") js_bytes=$(size "$OUT/gm-client-$name.js")"
done
echo "web: loader_bytes=$(( $(size "$OUT/boot.js") + $(size "$OUT/index.html") )) assets_bytes=$(du -sb "$OUT/assets" | cut -f1) out=$OUT"
for face in "$OUT"/assets/fonts/*.ttf; do
  echo "web: font $(basename "$face") bytes=$(size "$face") ${PACKER}_bytes=$(packed "$face")"
done
echo "web: page_words_bytes=$(size "$OUT/assets/page.en.json") page_words_${PACKER}_bytes=$(packed "$OUT/assets/page.en.json")"
