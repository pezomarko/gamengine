#!/usr/bin/env bash
# Puts a file on the console through GoldHEN's FTP server (no login), reads it back and compares
# the SHA-256 (docs/PS4.md 5). A package goes to /data/pkg, where Debug Settings > Game > Package
# Installer lists it; an eboot for the loader goes to /data/gm-port/loader (ps4/loader).
#   ps4/upload.sh FILE ADDRESS [REMOTE-DIR [REMOTE-NAME]]
# REMOTE-DIR default /data/pkg, REMOTE-NAME default FILE's own name (the loader wants eboot.bin).
# Then, as the kit's own upload script does, it looks again after PS4_SETTLE seconds (15): the
# kit's author saw the console take uploads back a minute later (sent from WSL).
# A signed program (an eboot: the fake SELF magic 4F 15 3D 1D) is not read back: GoldHEN's FTP hands
# it back unsigned, so its bytes differ although the upload is fine; the listing's size is checked.
# Environment: PS4_FTP_PORT (2121), PS4_SETTLE.
set -euo pipefail
# shellcheck source=ps4/env.sh
. "$(dirname "$0")/env.sh"
FILE="${1:?file}"
ADDRESS="${2:?console address}"
DIR="${3:-/data/pkg}"
DIR="/${DIR#/}"
DIR="${DIR%/}"
NAME="${4:-$(basename "$FILE")}"
URL="ftp://$ADDRESS:$PS4_FTP_PORT$DIR/"
ftp() { curl -sS --disable-epsv --connect-timeout 10 "$@"; }

[[ -f "$FILE" ]] || { echo "upload.sh: no file $FILE" >&2; exit 2; }
SIZE="$(stat -c %s "$FILE")"
WANT="$(sha256sum "$FILE" | cut -d' ' -f1)"
start=$SECONDS
ftp --ftp-create-dirs -T "$FILE" "$URL$NAME"
echo "upload.sh: $NAME ($SIZE bytes) sent to $URL in $((SECONDS - start)) s"

if [[ "$(head -c 4 "$FILE" | od -An -tx1 | tr -d ' \n')" == 4f153d1d ]]; then
  echo "upload.sh: a signed program (SELF): not read back (the console hands it back unsigned); size checked"
else
  back="$(mktemp)"
  trap 'rm -f "$back"' EXIT
  ftp -o "$back" "$URL$NAME"
  GOT="$(sha256sum "$back" | cut -d' ' -f1)"
  if [[ "$GOT" != "$WANT" ]]; then
    echo "upload.sh: read back $(stat -c %s "$back") bytes, sha256 $GOT; sent $WANT" >&2
    exit 1
  fi
  echo "upload.sh: read back, sha256 $GOT the same"
fi

# The listing's size, now and after the pause.
listed() { ftp "$URL" | tr -d '\r' | awk -v n="$NAME" '$NF == n { print $5 }'; }
[[ "$(listed)" == "$SIZE" ]] || { echo "upload.sh: the listing of $DIR does not show $NAME at $SIZE bytes" >&2; exit 1; }
settle="${PS4_SETTLE:-15}"
if ((settle > 0)); then
  sleep "$settle"
  [[ "$(listed)" == "$SIZE" ]] || { echo "upload.sh: $NAME left $DIR within $settle s" >&2; exit 1; }
  echo "upload.sh: still there after $settle s"
fi
