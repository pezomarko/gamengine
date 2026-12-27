#!/usr/bin/env bash
# AP9: the sizes at each commit named, in a worktree of the package's own under the session's
# scratch directory (so that the effects' worktree can be edited meanwhile), as AP8's sizes.sh
# took them: the native client built alone (COMMON.md 5), both browser builds raw and packed
# (SIZES_ONLY=1 scripts/check-web.sh), the manifest. One log a commit:
# ~/.cache/gamengine/logs/AP9/sizes-<commit>.log; the size lines are printed.
#   sizes.sh COMMIT...
set -uo pipefail
source gamengine-teams/env.sh
MAIN=the checkout-abilities-fx
W=scratch/ap9/sizes-tree
[ -d "$W/.git" ] || [ -f "$W/.git" ] || git -C "$MAIN" worktree add -q --detach "$W" HEAD
for c in "$@"; do
  git -C "$W" checkout -q --detach "$c" || { echo "no commit $c"; continue; }
  cd "$W"
  s="$(git rev-parse --short=8 HEAD)"
  log="logs/AP9/sizes-$s.log"
  {
    echo "commit $s ($(git log -1 --format=%s))"
    uptime
    free -g | sed -n 2p
    cargo build --release -p gm-client --locked -q
    echo "native $(stat -c %s target/release/gm-client)"
    SIZES_ONLY=1 scripts/check-web.sh
    for b in webgpu webgl; do
      f="target/web/gm-client-${b}_bg.wasm"
      echo "$b $(stat -c %s "$f") packed $(brotli -q 11 -c "$f" | wc -c)"
    done
    echo "manifest $(stat -c %s assets/built/content/manifest.gmc)"
    uptime
  } > "$log" 2>&1
  grep -E '^(commit|native|webgpu|webgl|manifest) ' "$log" | tr '\n' ';'; echo
done
