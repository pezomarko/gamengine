#!/usr/bin/env bash
# An opponent for the PS4's bot (gate 1b): gm-bot built for the PC by build-host.sh, playing in
# the zone of zone.sh (UDP 4433 on the PC's address) as one hunter, in the build image with the
# checkout read-only. It ends by itself after SECS seconds (default: until 14:00 tomorrow).
#   ps4/rust/pc-bot.sh start [SECS]|stop|log
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
src="$(cd "$here/../.." && pwd)"
nightly="$(sed -n 1p "$here/NIGHTLY")"
work="${PS4_RUST_WORK:-$HOME/ps4dev/gm-port/rust}"
name=gm-pc-bot
case "${1:-start}" in
  start)
    secs="${2:-$(( $(date -d 'tomorrow 14:00' +%s) - $(date +%s) ))}"
    [[ -x "$work/build/host-game/release/gm-bot" ]] || { echo "pc-bot.sh: build gm-bot first (build-host.sh -p gm-bot)" >&2; exit 2; }
    [[ -s "$work/zone/zone-cert.der" ]] || { echo "pc-bot.sh: no zone certificate: zone.sh start first" >&2; exit 2; }
    docker rm -f "$name" > /dev/null 2>&1 || true
    docker run -d --rm --name "$name" --user "$(id -u):$(id -g)" --cap-drop ALL \
      --security-opt no-new-privileges --cpus 2 --memory 2g \
      -v "${src}:/src:ro" -v "${work}/zone:/zone:ro" -v "${work}/build/host-game/release:/bin-host:ro" \
      -w /src "gm-ps4-rust:${nightly#nightly-}" \
      /bin-host/gm-bot --connect 192.168.1.20:4433 --cert /zone/zone-cert.der \
      --map assets/maps/built/arena.bsp --bots 1 --secs "$secs" --behaviour hunter --seed 7 \
      --names Ludovik > /dev/null
    echo "pc-bot.sh: $name up for $secs s"
    ;;
  stop) docker rm -f "$name" > /dev/null && echo "pc-bot.sh: $name stopped" ;;
  log) docker logs "$name" ;;
  *) echo "pc-bot.sh: start [SECS], stop or log" >&2; exit 2 ;;
esac
