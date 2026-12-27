#!/usr/bin/env bash
# A9 (2026-12-25): the brief's checks on the branch as committed, each one's output in
# cache/logs/A9/80-*.log. The budget is read twice: on main's bundle (its clips.gmk and
# manifest put back for the one run, then the branch's again) and on the branch's.
set -uo pipefail
source gamengine-teams/env.sh
ROOT=the checkout-abilities-art
L=logs/A9
BASE="${1:?the commit of main the branch stands on}"
cd "$ROOT"
echo "start $(date +%T) load $(cut -d' ' -f1-3 /proc/loadavg) at $(git rev-parse --short HEAD) on $BASE"; free -g | sed -n 2p; df -h HOME | tail -1
run() { local name="$1"; shift; local s=$(date +%s); "$@" > "$L/80-$name.log" 2>&1; local rc=$?;
        echo "$name: exit $rc in $(( $(date +%s) - s )) s, load $(cut -d' ' -f1-3 /proc/loadavg)"; tail -3 "$L/80-$name.log" | sed 's/^/    /'; }
git checkout -q "$BASE" -- assets/built/content/clips.gmk assets/built/content/manifest.gmc
run budgets-main scripts/check-budgets.sh
git checkout -q HEAD -- assets/built/content/clips.gmk assets/built/content/manifest.gmc
run budgets scripts/check-budgets.sh
run build-py-check python3 scripts/art/build.py check
run build-py-self-test python3 scripts/art/build.py check --self-test
run content-check-built cargo run -q -p gm-tools --locked -- content check --built assets/built/content
run content-report ./target/debug/gm-tools content report
run tests cargo test -p gm-model -p gm-content -p gm-tools --locked
run fmt cargo fmt --all -- --check
run clippy cargo clippy -p gm-tools --all-targets --locked -- -D warnings -D clippy::ignore_without_reason
echo "git status after the checks:"; git status --short | sed 's/^/    /'
echo "done $(date +%T)"
