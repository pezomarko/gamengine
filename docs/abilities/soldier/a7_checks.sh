#!/usr/bin/env bash
# A7: the committed bundle built from the worktree (VERSION 59), then the brief's checks, each one's
# output in cache/logs/A7/80-*.log. Run after the captures (the bundle's folder is
# where the world's tiles are linked from).
set -uo pipefail
source gamengine-teams/env.sh
ROOT=the checkout-abilities-art
L=logs/A7
cd "$ROOT"
echo "start $(date +%T) load $(cut -d' ' -f1-3 /proc/loadavg)"; free -g | head -2; df -h HOME | tail -1
run() { local name="$1"; shift; local s=$(date +%s); "$@" > "$L/80-$name.log" 2>&1; local rc=$?;
        echo "$name: exit $rc in $(( $(date +%s) - s )) s, load $(cut -d' ' -f1-3 /proc/loadavg)"; tail -3 "$L/80-$name.log" | sed 's/^/    /'; }
run content-build ./target/debug/gm-tools content build
run build-py-check python3 scripts/art/build.py check
run build-py-self-test python3 scripts/art/build.py check --self-test
run content-check-built cargo run -q -p gm-tools --locked -- content check --built assets/built/content
run content-report ./target/debug/gm-tools content report
run budgets scripts/check-budgets.sh
run tests cargo test -p gm-model -p gm-content -p gm-tools --locked
run fmt cargo fmt --all -- --check
run clippy cargo clippy -p gm-tools --all-targets --locked -- -D warnings -D clippy::ignore_without_reason
echo "done $(date +%T)"
