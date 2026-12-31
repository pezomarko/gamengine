#!/usr/bin/env bash
# Downloads URL to OUT in PARTS byte ranges at once (default 8), each resumed when the server drops
# it, then joins them: the servers the kit's sources come from give one connection about 100 KB/s
# (2026-12-31: GitHub's releases, PacBrew's repository), several connections that much each. A
# server without ranges gets one plain download. The caller checks the SHA-256.
#   ps4/fetch.sh URL OUT [PARTS]
set -euo pipefail
URL="${1:?url}"
OUT="${2:?output file}"
PARTS="${3:-8}"
size="$(curl -fsSLI --http1.1 "$URL" | tr -d '\r' | awk 'tolower($1) == "content-length:" { n = $2 } END { print n + 0 }')"
ranges="$(curl -fsSLI --http1.1 "$URL" | tr -d '\r' | awk 'tolower($1) == "accept-ranges:" { r = $2 } END { print r }')"
if ((size < 4 * 1048576)) || [[ "$ranges" != bytes ]]; then
  curl -fsSL --http1.1 --retry 5 -o "$OUT" "$URL"
  exit 0
fi
tmp="$OUT.parts"
mkdir -p "$tmp"
step=$(((size + PARTS - 1) / PARTS))
pids=()
for ((i = 0; i < PARTS; i++)); do
  from=$((i * step))
  to=$((from + step - 1))
  ((to < size)) || to=$((size - 1))
  (
    want=$((to - from + 1))
    for try in 1 2 3 4 5 6 7 8; do
      have=0
      [[ -f "$tmp/$i" ]] && have="$(stat -c %s "$tmp/$i")"
      ((have < want)) || exit 0
      curl -fsSL --http1.1 -r "$((from + have))-$to" "$URL" >>"$tmp/$i" || sleep "$try"
    done
    echo "fetch.sh: part $i of $URL did not come" >&2
    exit 1
  ) &
  pids+=($!)
done
status=0
for p in "${pids[@]}"; do wait "$p" || status=1; done
((status == 0)) || exit 1
for ((i = 0; i < PARTS; i++)); do cat "$tmp/$i"; done >"$OUT.joined"
[[ "$(stat -c %s "$OUT.joined")" == "$size" ]] || { echo "fetch.sh: joined $(stat -c %s "$OUT.joined") of $size bytes" >&2; exit 1; }
mv "$OUT.joined" "$OUT"
rm -rf "$tmp"
