#!/usr/bin/env bash
# Fetch the art pipelines' sources (scripts/art/sources.toml) into the cache, check each
# against its pinned size and SHA-256, and unpack it. Nothing is written to the repository.
#
#   scripts/art/fetch-sources.sh [KEY ...]     every source, or the ones named
#   scripts/art/fetch-sources.sh --list        the rows and where each is in the cache
#
# The cache is $GM_ART_CACHE (default ~/.cache/gamengine/art): <key>/<file>, unpacked to
# <key>/unpacked/. A file already there with the right hash is not fetched again, so a
# download that cannot be automated is done once by hand: the script says which page,
# which file name and which hash, and where to put it.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
MANIFEST="$ROOT/scripts/art/sources.toml"
CACHE="${GM_ART_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/gamengine/art}"
UA="gamengine-art-fetch/1"

rows() {
  python3 -I - "$MANIFEST" <<'PY'
import sys, tomllib
for s in tomllib.load(open(sys.argv[1], 'rb'))['source']:
    print('\t'.join(str(s.get(k, '')) or '-' for k in ('key', 'url', 'itch', 'file', 'bytes', 'sha256', 'unpack', 'hand')))
PY
}
# (An empty field is written `-`: tabs are whitespace to `read`, which folds two into one.)

sha_of() { sha256sum "$1" | cut -d' ' -f1; }
size_of() { wc -c < "$1" | tr -d ' '; }

by_hand() {  # key url file sha why
  cat >&2 <<EOF
fetch-sources: $1: $5
  Download it by hand:
    page    $2
    file    $3
    sha256  $4
  and put it at
    $CACHE/$1/$3
  then run this script again.
EOF
}

# itch.io's free download, without a browser: the page's CSRF token, the download page's
# key, the upload's signed URL.
itch() {  # url upload out
  local url="$1" id="$2" out="$3" jar csrf dl file
  jar="$(mktemp)"
  csrf="$(curl -fsSL -A "$UA" -c "$jar" -b "$jar" "$url" \
    | /usr/bin/grep -o 'name="csrf_token" [a-z]*="[^"]*"' | head -1 | sed 's/^name="csrf_token" [a-z]*="//; s/"$//')" || true
  [[ -n "$csrf" ]] || { rm -f "$jar"; return 1; }
  dl="$(curl -fsSL -A "$UA" -c "$jar" -b "$jar" -X POST "$url/download_url" --data-urlencode "csrf_token=$csrf" \
    | python3 -I -c 'import sys, json; print(json.load(sys.stdin).get("url", ""))')" || true
  [[ -n "$dl" ]] || { rm -f "$jar"; return 1; }
  curl -fsSL -A "$UA" -c "$jar" -b "$jar" -o /dev/null "$dl" || true
  file="$(curl -fsSL -A "$UA" -c "$jar" -b "$jar" -X POST "$url/file/$id" \
    --data-urlencode "csrf_token=$csrf" --data-urlencode "source=view_game" \
    | python3 -I -c 'import sys, json; print(json.load(sys.stdin).get("url", ""))')" || true
  [[ -n "$file" ]] || { rm -f "$jar"; return 1; }
  curl -fSL --no-progress-meter --retry 3 -A "$UA" -b "$jar" -o "$out" "$file"
  local ok=$?
  rm -f "$jar"
  return $ok
}

if [[ "${1:-}" == "--list" ]]; then
  rows | while IFS=$'\t' read -r key url _ file bytes sha _ _; do
    state=missing; [[ -f "$CACHE/$key/$file" ]] && state=present
    printf '%-32s %-9s %11s  %s\n    %s\n    %s\n' "$key" "$state" "$bytes" "$sha" "$url" "$CACHE/$key/$file"
  done
  exit 0
fi

wanted=("$@")
failed=0
while IFS=$'\t' read -r key url itch_id file bytes sha unpack hand; do
  [[ "$itch_id" == "-" ]] && itch_id=""
  if (( ${#wanted[@]} )) && [[ ! " ${wanted[*]} " == *" $key "* ]]; then continue; fi
  dir="$CACHE/$key"; path="$dir/$file"
  mkdir -p "$dir"
  if [[ ! -f "$path" ]]; then
    echo "fetch-sources: $key: fetching $file ($bytes bytes)"
    if [[ "$hand" != "-" ]]; then
      by_hand "$key" "$url" "$file" "$sha" "no script can fetch it: $hand"; failed=1; continue
    elif [[ -n "$itch_id" ]]; then
      itch "$url" "$itch_id" "$path.part" || { rm -f "$path.part"; by_hand "$key" "$url" "$file" "$sha" "the itch.io download could not be walked"; failed=1; continue; }
    else
      curl -fSL --no-progress-meter --retry 3 -A "$UA" -o "$path.part" "$url" || { rm -f "$path.part"; by_hand "$key" "$url" "$file" "$sha" "the download failed"; failed=1; continue; }
    fi
    mv "$path.part" "$path"
  fi
  got="$(sha_of "$path")"
  if [[ "$got" != "$sha" || "$(size_of "$path")" != "$bytes" ]]; then
    by_hand "$key" "$url" "$file" "$sha" "$path is $(size_of "$path") bytes with sha256 $got: not the pinned file (the publisher may have replaced it; move it away to fetch again)"
    failed=1; continue
  fi
  if [[ "$unpack" == "zip" && "$(cat "$dir/unpacked/.sha256" 2>/dev/null)" != "$sha" ]]; then
    mkdir -p "$dir/unpacked"
    python3 -I -c 'import sys, zipfile; zipfile.ZipFile(sys.argv[1]).extractall(sys.argv[2])' "$path" "$dir/unpacked"
    printf '%s' "$sha" > "$dir/unpacked/.sha256"
  fi
  echo "fetch-sources: $key: ok ($path)"
done < <(rows)
exit $failed
