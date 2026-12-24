#!/usr/bin/env bash
# Matrix gate (MATRIX.md 11, PLAN.md 11.8 Phase 3): eight ironclads against eight blades must be
# decided for the ironclads, the blades re-specced to frostweavers must beat the ironclads, and
# blades must beat frostweavers (the cycle closes). A mirror match must be even. Runs the bot
# brains straight through the simulation on the arena map; a few seconds of wall clock. Then the
# counter-pick over the real protocol, some minutes.
set -euo pipefail
cd "$(dirname "$0")/.."
if [ ! -f assets/maps/built/arena.bsp ]; then
  echo "check-matrix: assets/maps/built/arena.bsp missing; build it with gm-tools map build" >&2
  exit 1
fi
cargo test -q -p gm-bot --release --locked --test arena -- --nocapture "$@"
# And over the wire, at 150 ms and 3% loss: the team that counter-picks takes more of the kills
# than the same team that does not, sixteen matches a side (a rate: no single match in the fast
# lane can hold it, crates/gm-server/tests/counterpick.rs).
exec cargo test -q -p gm-server --release --locked --test counterpick -- --ignored --nocapture
