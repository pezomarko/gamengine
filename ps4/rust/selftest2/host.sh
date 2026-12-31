#!/usr/bin/env bash
# selftest2 on the PC (Linux): built in a copy of the checkout (/work/game-host, so that its
# path dependency on gm-net resolves), then run against the PC servers on the PC's LAN address,
# the way the console reaches them: ../selftest/serve.sh (TCP 47101, UDP 47102) and
# ./serve.sh (QUIC 47103) must be up. Runs in the image:
#   ps4/rust/run.sh /src/ps4/rust/selftest2/host.sh [SERVER_IP]     default 192.168.1.20
# Results: /work/out/selftest2-host/selftest2.txt. Exit 0 when no line is FAIL.
set -euo pipefail
server="${1:-192.168.1.20}"
mkdir -p /work/game-host /work/out/selftest2-host
tar -C /src --exclude=./target --exclude=./.git -cf - . | tar -C /work/game-host -xf -
cd /work/game-host/ps4/rust/selftest2
CARGO_TARGET_DIR=/work/build/selftest2-host cargo build --release --locked
cd /work/out/selftest2-host
/work/build/selftest2-host/release/selftest2 --server "$server" --cert /work/zone/quic-cert.der
