#!/usr/bin/env bash
# Fetch the art pipelines' sources (scripts/art/sources.toml) into the cache, check each
# against its pinned size and SHA-256, and unpack it. Nothing is written to the repository.
#
#   scripts/art/fetch-sources.sh [KEY ...]     every source, or the ones named
#   scripts/art/fetch-sources.sh --list        the rows and where each is in the cache
#
# The cache is $GM_ART_CACHE (default ~/.cache/gamengine/art): <key>/<file>, unpacked to
# <key>/unpacked/. A file already there with the right hash is not fetched again. One that is
# not there is taken from the row's `mirror` (a release of this repository) where it has one,
# else from its origin; wherever it came from, a download that is not the pinned file is
# thrown away and the next place is asked. What no place gives is done once by hand: the
# script says which page, which file name and which hash, and where to put it.
# ($GM_ART_SOURCES names another table: `build.py check --self-test` fetches from one.)
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
MANIFEST="${GM_ART_SOURCES:-$ROOT/scripts/art/sources.toml}"
CACHE="${GM_ART_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/gamengine/art}"
UA="gamengine-art-fetch/1"

rows() {
  python3 -I - "$MANIFEST" <<'PY'
import sys, tomllib
for s in tomllib.load(open(sys.argv[1], 'rb'))['source']:
    print('\t'.join(str(s.get(k, '')) or '-' for k in ('key', 'url', 'itch', 'file', 'bytes', 'sha256', 'unpack', 'hand', 'mirror')))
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

direct() { curl -fSL --no-progress-meter --retry 3 -A "$UA" -o "$2" "$1"; }  # url out

# One place asked for a file: the command writes $path.part, which gets the file's name in
# the cache only when it is the pinned file. Otherwise it is gone, and `said` is why.
take() {  # where path bytes sha command...
  local where="$1" path="$2" bytes="$3" sha="$4"; shift 4
  if ! "$@"; then
    said="$where: the download failed"
  elif [[ "$(size_of "$path.part")" != "$bytes" || "$(sha_of "$path.part")" != "$sha" ]]; then
    said="$where gave $(size_of "$path.part") bytes with sha256 $(sha_of "$path.part"): not the pinned file"
  else
    mv "$path.part" "$path"; return 0
  fi
  rm -f "$path.part"
  echo "fetch-sources: $said" >&2
  return 1
}

if [[ "${1:-}" == "--list" ]]; then
  rows | while IFS=$'\t' read -r key url _ file bytes sha _ _ _; do
    state=missing; [[ -f "$CACHE/$key/$file" ]] && state=present
    printf '%-32s %-9s %11s  %s\n    %s\n    %s\n' "$key" "$state" "$bytes" "$sha" "$url" "$CACHE/$key/$file"
  done
  exit 0
fi

wanted=("$@")
failed=0
while IFS=$'\t' read -r key url itch_id file bytes sha unpack hand mirror; do
  if (( ${#wanted[@]} )) && [[ ! " ${wanted[*]} " == *" $key "* ]]; then continue; fi
  dir="$CACHE/$key"; path="$dir/$file"
  mkdir -p "$dir"
  if [[ ! -f "$path" ]]; then
    echo "fetch-sources: $key: fetching $file ($bytes bytes)"
    if [[ "$mirror" != "-" ]] && take "$mirror" "$path" "$bytes" "$sha" direct "$mirror" "$path.part"; then
      :
    elif [[ "$hand" != "-" ]]; then
      by_hand "$key" "$url" "$file" "$sha" "no script can fetch it from its page: $hand"; failed=1; continue
    elif [[ "$itch_id" != "-" ]]; then
      take "$url" "$path" "$bytes" "$sha" itch "$url" "$itch_id" "$path.part" \
        || { by_hand "$key" "$url" "$file" "$sha" "$said (an itch.io page, walked without a browser; the publisher may have replaced the file)"; failed=1; continue; }
    else
      take "$url" "$path" "$bytes" "$sha" direct "$url" "$path.part" \
        || { by_hand "$key" "$url" "$file" "$sha" "$said"; failed=1; continue; }
    fi
  fi
  got="$(sha_of "$path")"
  if [[ "$got" != "$sha" || "$(size_of "$path")" != "$bytes" ]]; then
    by_hand "$key" "$url" "$file" "$sha" "$path is $(size_of "$path") bytes with sha256 $got: not the pinned file (move it away to fetch again)"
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
