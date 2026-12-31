#!/usr/bin/env bash
# Puts a folder's files on the console through GoldHEN's FTP server (docs/PS4.md 9): the client's
# folder for the loader (/data/gm-port/client: the eboots, the game's assets, runs.txt, scripts),
# its tree kept. Many files go in one curl call (one connection), changed files only: a file whose
# SHA-256 is the one LOCAL/.pushed says was sent last, and whose size the console's listing shows,
# is left alone. After sending, every sent file's size is checked in its folder's listing (a signed
# eboot is not read back: GoldHEN's FTP hands it back unsigned; stage 2's upload.sh says why).
#   ps4/client/push.sh ADDRESS LOCAL_DIR REMOTE_DIR [--all]
# --all sends every file whatever .pushed says. Environment: PS4_FTP_PORT (2121).
set -euo pipefail
ADDRESS="${1:?console address}"
LOCAL="${2:?local folder}"
REMOTE="${3:?remote folder}"
ALL=0
[[ "${4:-}" == --all ]] && ALL=1
REMOTE="/${REMOTE#/}"
REMOTE="${REMOTE%/}"
URL="ftp://$ADDRESS:${PS4_FTP_PORT:-2121}"
ftp() { curl -sS --disable-epsv --connect-timeout 10 --max-time 600 "$@"; }
cd "$LOCAL"
manifest=.pushed
touch "$manifest"

declare -A sent_sha
while read -r sha path; do sent_sha["$path"]="$sha"; done < "$manifest"
# The console's listing of a folder: "SIZE NAME" lines (cached per folder).
declare -A listed
listing() {
  local dir="$1"
  if [[ -z "${listed[$dir]+x}" ]]; then
    listed["$dir"]="$(ftp "$URL$dir/" 2>/dev/null | tr -d '\r' | awk '{ n = $9; for (i = 10; i <= NF; i++) n = n " " $i; print $5, n }' || true)"
  fi
  printf '%s\n' "${listed[$dir]}"
}
remote_size() { listing "$1" | awk -v n="$2" '{ s = $1; $1 = ""; sub(/^ /, ""); if ($0 == n) print s }'; }

mapfile -t files < <(find . -type f ! -name "$manifest" | sed 's#^\./##' | sort)
todo=()
for f in "${files[@]}"; do
  sha="$(sha256sum "$f" | cut -d' ' -f1)"
  dir="$REMOTE/$(dirname "$f")"
  dir="${dir%/.}"
  if ((ALL == 0)) && [[ "${sent_sha[$f]:-}" == "$sha" && "$(remote_size "$dir" "$(basename "$f")")" == "$(stat -c %s "$f")" ]]; then
    continue
  fi
  todo+=("$f")
done
echo "push.sh: ${#todo[@]} of ${#files[@]} files to send to $URL$REMOTE"
start=$SECONDS
bytes=0
for ((i = 0; i < ${#todo[@]}; i += 25)); do
  args=()
  for f in "${todo[@]:i:25}"; do
    args+=(-T "$f" "$URL$REMOTE/$f")
    bytes=$((bytes + $(stat -c %s "$f")))
  done
  ftp --ftp-create-dirs "${args[@]}"
done
echo "push.sh: $bytes bytes sent in $((SECONDS - start)) s"

# Every sent file's size in its folder's listing, read again.
unset listed
declare -A listed
bad=0
for f in "${todo[@]}"; do
  dir="$REMOTE/$(dirname "$f")"
  dir="${dir%/.}"
  got="$(remote_size "$dir" "$(basename "$f")")"
  want="$(stat -c %s "$f")"
  if [[ "$got" != "$want" ]]; then
    echo "push.sh: $dir/$(basename "$f") is ${got:-not there} on the console, $want here" >&2
    bad=1
    continue
  fi
  sent_sha["$f"]="$(sha256sum "$f" | cut -d' ' -f1)"
done
for f in "${!sent_sha[@]}"; do printf '%s %s\n' "${sent_sha[$f]}" "$f"; done | sort -k2 > "$manifest"
((bad == 0)) || exit 1
echo "push.sh: every file sent is on the console at its size"
