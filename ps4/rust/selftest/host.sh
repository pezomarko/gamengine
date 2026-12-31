#!/usr/bin/env bash
# The self-test on the PC (Linux), against the PC server in the same container: what must pass
# before a package goes to the console. Runs in the image:
#   ps4/rust/run.sh /src/ps4/rust/selftest/host.sh
# Results: /work/out/selftest-host/selftest-host.txt. Exit 0 when no line is FAIL.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
out=/work/out/selftest-host
mkdir -p "$out"
export CARGO_TARGET_DIR=/work/build/selftest-host
(cd "$here" && cargo build --release --bin selftest-host)
python3 -I "$here/pc-server.py" 47101 47102 > "$out/pc-server.log" 2>&1 &
server=$!
trap 'kill $server 2>/dev/null || true' EXIT
for _ in $(seq 50); do
  python3 -c 'import socket; socket.create_connection(("127.0.0.1", 47101), 1).close()' 2>/dev/null && break
  sleep 0.1
done
printf 'final_panic = main\n' > "$out/selftest-host.cfg"
cd "$out"
set +e
GM_SELFTEST_CFG="$out/selftest-host.cfg" "$CARGO_TARGET_DIR/release/selftest-host" "$out/selftest-host.txt" 2> "$out/stderr.txt"
rc=$?
set -e
echo "host.sh: selftest-host exited $rc (134 is the deliberate final panic)"
grep -c '^PASS' "$out/selftest-host.txt" | sed 's/^/host.sh: PASS lines: /'
if grep '^FAIL' "$out/selftest-host.txt"; then
  echo "host.sh: FAIL lines above" >&2
  exit 1
fi
grep -q '^PANIC .*deliberate panic on the main thread' "$out/selftest-host.txt" \
  || { echo "host.sh: the final panic line is missing" >&2; exit 1; }
echo "host.sh: no FAIL line; the final panic was logged"
