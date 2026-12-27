#!/usr/bin/env bash
# AP9: the lint lines and the checks the brief names, one after another, at the checked-out
# commit of the effects' worktree. Each line's exit code is printed; nothing stops the run.
#   checks.sh [quick]     quick: fmt, the content check and the three crates' tests only
source gamengine-teams/env.sh
cd the checkout-abilities-fx
echo "commit $(git rev-parse --short=8 HEAD) ($(git rev-parse --abbrev-ref HEAD)) on $(git rev-parse --short=8 origin/main) (origin/main); $(date +%T)"; uptime; free -g | sed -n 2p
git status --short | head -5
step() { echo; echo "== $*"; "$@" 2>&1 | tail -${TAIL:-6}; echo "exit ${PIPESTATUS[0]}"; }
step cargo fmt --all -- --check
if [ "${1:-}" != quick ]; then
step cargo clippy --workspace --all-targets --locked -- -D warnings -D clippy::ignore_without_reason
step cargo clippy -p gm-client --target wasm32-unknown-unknown --locked -- -D warnings
step cargo clippy -p gm-client --target wasm32-unknown-unknown --locked --features webgl -- -D warnings
step cargo machete
fi
step cargo run -q -p gm-tools --locked -- content check --built assets/built/content
if [ "${1:-}" != quick ]; then
TAIL=12 step scripts/check-budgets.sh
fi
TAIL=40 step bash -c "cargo test -p gm-model -p gm-content -p gm-tools -p gm-client --locked 2>&1 | grep -E '^error|panicked|FAILED|test result|ignored'"
echo; uptime
