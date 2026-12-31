#!/usr/bin/env bash
# The QUIC side of selftest2 on the PC: `selftest2 --serve` (built for the PC by host.sh) in the
# build image, UDP 47103 published on the PC's address; its certificate goes to
# ~/ps4dev/gm-port/rust/zone/quic-cert.der (to the console next to selftest2). The TCP and UDP
# echo of ../selftest/serve.sh are needed too.
#   ps4/rust/selftest2/serve.sh start|stop|log
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
nightly="$(sed -n 1p "$here/../NIGHTLY")"
work="${PS4_RUST_WORK:-$HOME/ps4dev/gm-port/rust}"
name=gm-quic-echo
case "${1:-start}" in
  start)
    bin="$work/build/selftest2-host/release"
    [[ -x "$bin/selftest2" ]] || { echo "serve.sh: build it first (selftest2/host.sh)" >&2; exit 2; }
    mkdir -p "$work/zone"
    rm -f "$work/zone/quic-cert.der"
    docker rm -f "$name" > /dev/null 2>&1 || true
    docker run -d --rm --name "$name" --user "$(id -u):$(id -g)" --cap-drop ALL \
      --security-opt no-new-privileges -p 47103:47103/udp -v "${work}/zone:/zone" \
      -v "${bin}:/bin-host:ro" "gm-ps4-rust:${nightly#nightly-}" \
      /bin-host/selftest2 --serve 0.0.0.0:47103 --cert-out /zone/quic-cert.der > /dev/null
    for _ in $(seq 100); do [[ -s "$work/zone/quic-cert.der" ]] && break; sleep 0.1; done
    echo "serve.sh: $name up on UDP 47103; certificate $work/zone/quic-cert.der"
    ;;
  stop) docker rm -f "$name" > /dev/null && echo "serve.sh: $name stopped" ;;
  log) docker logs "$name" ;;
  *) echo "serve.sh: start, stop or log" >&2; exit 2 ;;
esac
