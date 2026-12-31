#!/usr/bin/env bash
# Is the console ready for the port's scripts (docs/PS4.md 5)? Asks, without changing anything:
# does it answer at all, which of GoldHEN's servers listen (FTP 2121, the kernel log 3232, the
# BinLoader 9090, a payload loader on 9020/9021, the Remote Package Installer's 12800), and lists
# /data/pkg and the folders the port writes.
#   ps4/probe.sh ADDRESS
set -euo pipefail
# shellcheck source=ps4/env.sh
. "$(dirname "$0")/env.sh"
ADDRESS="${1:?console address}"
if ping -c 1 -W 2 "$ADDRESS" >/dev/null 2>&1; then echo "ping: answers"; else echo "ping: no answer"; fi
for p in 2121 3232 9090 9020 9021 12800; do
  # shellcheck disable=SC2016  # the inner shell expands them
  if timeout 3 bash -c 'exec 3<>"/dev/tcp/$1/$2"' _ "$ADDRESS" "$p" 2>/dev/null; then
    echo "port $p: open"
  else
    echo "port $p: closed"
  fi
done
ftp() { curl -sS --disable-epsv --connect-timeout 5 --max-time 20 "$@"; }
for d in /data/pkg /data/ps4-kit /data/gm-port /data/gm-port/loader /data/Crema/gpu; do
  echo "== $d"
  ftp "ftp://$ADDRESS:$PS4_FTP_PORT$d/" 2>&1 | tr -d '\r' || true
done
