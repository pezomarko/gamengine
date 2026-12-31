#!/usr/bin/env bash
# The console steps of stage 1 over GoldHEN's FTP (port 2121, no login), all within /data/pkg
# and /data/gm-port (ps4/rust/README.md). Runs on the host (curl only).
#   console.sh pkg FILE                 upload a package to /data/pkg, read it back, compare
#   console.sh eboot FILE DIR           upload an eboot to /data/gm-port/DIR/eboot.bin; GoldHEN
#                                       hands a signed program back unsigned, so the listing's
#                                       size is compared, not the bytes
#   console.sh file FILE DIR            upload any file to /data/gm-port/DIR/
#   console.sh next PATH                make stage 0's loader (gm-port loader) start PATH next
#                                       (/data/gm-port/loader/next.txt; "" removes the line)
#   console.sh get DIR LOCAL            fetch the files of /data/gm-port/DIR into LOCAL
# Environment: PS4_ADDRESS (192.168.1.151).
set -euo pipefail
addr="${PS4_ADDRESS:-192.168.1.151}"
url="ftp://$addr:2121"
ftp() { curl -sS --disable-epsv --connect-timeout 10 "$@"; }
listed() { ftp "$1" | tr -d '\r' | awk -v n="$2" '$NF == n { print $5 }'; }
case "${1:-}" in
  pkg)
    f="$2" n="$(basename "$2")"
    ftp --ftp-create-dirs -T "$f" "$url/data/pkg/"
    tmp="$(mktemp)"; trap 'rm -f "$tmp"' EXIT
    ftp -o "$tmp" "$url/data/pkg/$n"
    cmp -s "$tmp" "$f" || { echo "console.sh: $n read back different" >&2; exit 1; }
    echo "console.sh: /data/pkg/$n ($(stat -c %s "$f") bytes), read back identical"
    ;;
  eboot|file)
    f="$2" d="/data/gm-port/${3#/}"
    n="$(basename "$f")"; [[ "$1" == eboot ]] && n=eboot.bin
    ftp --ftp-create-dirs -T "$f" "$url$d/$n"
    size="$(listed "$url$d/" "$n")"
    [[ "$size" == "$(stat -c %s "$f")" ]] || { echo "console.sh: $d/$n listed at $size bytes, sent $(stat -c %s "$f")" >&2; exit 1; }
    echo "console.sh: $d/$n ($size bytes)"
    ;;
  next)
    tmp="$(mktemp)"; trap 'rm -f "$tmp"' EXIT
    printf '%s\n' "$2" > "$tmp"
    ftp --ftp-create-dirs -T "$tmp" "$url/data/gm-port/loader/next.txt"
    echo "console.sh: the loader starts next: $(ftp "$url/data/gm-port/loader/next.txt")"
    ;;
  get)
    d="/data/gm-port/${2#/}" local="$3"
    mkdir -p "$local"
    for n in $(ftp "$url$d/" | tr -d '\r' | awk '$1 !~ /^d/ { print $NF }'); do
      ftp -o "$local/$n" "$url$d/$n"
    done
    ls -la "$local"
    ;;
  *) sed -n '2,13p' "$0" >&2; exit 2 ;;
esac
