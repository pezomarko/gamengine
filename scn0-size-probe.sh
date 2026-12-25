#!/usr/bin/env bash
# SCN-0: the browser builds with and without the scene probe; sizes after wasm-opt and brotli.
set -uo pipefail
OUT="${GM_OUT:-target/scn0-probe}"; mkdir -p "$OUT"
scripts/fetch-web-tools.sh >/dev/null || exit 9
T=tools/web; [ -x "$T/wasm-opt" ] || T="${WEB_TOOLS_DIR:-tools/web}"
one() { # name, label, cargo args...
  local name="$1" label="$2"; shift 2
  cargo build -p gm-client --locked --target wasm32-unknown-unknown --profile web "$@" 2>&1 | tail -3 || return 1
  mkdir -p "$OUT/$label"
  "$T/wasm-bindgen" --target web --no-typescript --out-dir "$OUT/$label" --out-name "gm-client-$name" target/wasm32-unknown-unknown/web/gm-client.wasm || return 1
  "$T/wasm-opt" -Oz --enable-bulk-memory --enable-bulk-memory-opt --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals --enable-reference-types --enable-multivalue --enable-call-indirect-overlong -o "$OUT/$label/gm-client-${name}_bg.wasm" "$OUT/$label/gm-client-${name}_bg.wasm" || return 1
  local f="$OUT/$label/gm-client-${name}_bg.wasm"
  echo "SIZE $label $name wasm $(stat -c %s "$f") packed $(brotli -q 11 -c "$f" | wc -c)"
}
rc=0
one webgpu base || rc=1
one webgl base --features webgl || rc=1
one webgpu probe --features scene-probe || rc=1
one webgl probe --features webgl,scene-probe || rc=1
rm -f "$OUT"/*/*.wasm "$OUT"/*/*.js
exit $rc
