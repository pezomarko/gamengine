#!/usr/bin/env bash
# A zone on the PC for the PS4's bot (gate 1b): gm-server built by build-host.sh, run in the
# build image with the checkout read-only, UDP 4433 published on the PC's address, the
# certificate written to the work folder (~/ps4dev/gm-port/rust/zone/zone-cert.der), which goes
# to the console next to the bot.
#   ps4/rust/zone.sh start [MAP]|stop|log        MAP default assets/maps/built/arena.bsp
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
src="$(cd "$here/../.." && pwd)"
nightly="$(sed -n 1p "$here/NIGHTLY")"
work="${PS4_RUST_WORK:-$HOME/ps4dev/gm-port/rust}"
name=gm-zone
case "${1:-start}" in
  start)
    map="${2:-assets/maps/built/arena.bsp}"
    [[ -x "$work/build/host-game/release/gm-server" ]] || { echo "zone.sh: build gm-server first (build-host.sh -p gm-server)" >&2; exit 2; }
    mkdir -p "$work/zone"
    docker rm -f "$name" > /dev/null 2>&1 || true
    docker run -d --rm --name "$name" --user "$(id -u):$(id -g)" --cap-drop ALL \
      --security-opt no-new-privileges --cpus 4 --memory 8g -p 4433:4433/udp \
      -v "${src}:/src:ro" -v "${work}/zone:/zone" -v "${work}/build/host-game/release:/bin-host:ro" \
      -w /src "gm-ps4-rust:${nightly#nightly-}" \
      /bin-host/gm-server --map "$map" --listen 0.0.0.0:4433 --cert-out /zone/zone-cert.der > /dev/null
    for _ in $(seq 100); do [[ -s "$work/zone/zone-cert.der" ]] && break; sleep 0.1; done
    echo "zone.sh: $name up on UDP 4433 with $map; certificate $work/zone/zone-cert.der"
    ;;
  stop) docker rm -f "$name" > /dev/null && echo "zone.sh: $name stopped" ;;
  log) docker logs "$name" ;;
  *) echo "zone.sh: start [MAP], stop or log" >&2; exit 2 ;;
esac
