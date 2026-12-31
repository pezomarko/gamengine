#!/usr/bin/env bash
# Starts the PC side of the self-test (pc-server.py) in the build image, in the background, with
# its two ports published on the PC's address (Docker's published ports reach the PC through its
# firewall): TCP 47101 and UDP 47102, the defaults of selftest.cfg, and the TCP echo on ports 80
# and 443 as well (net_probe: does the console refuse TCP by port?). Its log: docker logs NAME.
#   ps4/rust/selftest/serve.sh start|stop|log
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
nightly="$(sed -n 1p "$here/../NIGHTLY")"
name=gm-selftest-server
case "${1:-start}" in
  start)
    docker rm -f "$name" > /dev/null 2>&1 || true
    docker run -d --rm --name "$name" --user "$(id -u):$(id -g)" --cap-drop ALL \
      --security-opt no-new-privileges -p 47101:47101 -p 47102:47102/udp \
      -p 80:47101 -p 443:47101 \
      -v "${here}:/selftest:ro" "gm-ps4-rust:${nightly#nightly-}" \
      python3 -I /selftest/pc-server.py 47101 47102 > /dev/null
    echo "serve.sh: $name up (TCP 47101, UDP 47102)"
    ;;
  stop) docker rm -f "$name" > /dev/null && echo "serve.sh: $name stopped" ;;
  log) docker logs "$name" ;;
  *) echo "serve.sh: start, stop or log" >&2; exit 2 ;;
esac
