#!/usr/bin/env bash
# A9 (2026-12-25): one commit of the Elder's clips. The rows of the clips named so far (a9_write.py), the
# pin test and MODELS.md 9.1 (a9_docs.py), the new clips baked fresh twice from Blender (never from the kept
# samples) and compared, the bundle built, the content check and the clip tests run, then the commit.
#
#   a9_commit.sh ONLY NEW MSGFILE [EXTRA_PATH ...]      ONLY: the clips so far, NEW: this commit's
set -euo pipefail
source gamengine-teams/env.sh
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT=the checkout-abilities-art
W=cache/art-work/A9
L=logs/A9
ONLY="$1"; NEW="$2"; MSG="$3"; shift 3
TAG="${NEW//,/+}"
cd "$ROOT"
echo "== $TAG $(date +%T) load $(cut -d' ' -f1-3 /proc/loadavg)"; free -g | sed -n 2p
python3 -I "$HERE/a9_write.py" "$ROOT" "$W" --only "$ONLY"
python3 -I "$HERE/a9_docs.py" "$ROOT" "$W" --only "$ONLY"
files=()
for k in ${NEW//,/ }; do files+=("assets/content/anims/$k.gmk"); done
for n in 1 2; do
  rm -rf "$W/bake/$TAG-$n"; mkdir -p "$W/bake/$TAG-$n"
  GM_ART_WORK="$W/bake/$TAG-$n" python3 scripts/art/clips.py ${NEW//,/ } > "$L/40-bake-$TAG-$n.log" 2>&1
  sha256sum "${files[@]}" > "$W/bake/$TAG-$n/sha256.txt"
done
if ! cmp -s "$W/bake/$TAG-1/sha256.txt" "$W/bake/$TAG-2/sha256.txt"; then echo "the two bakes differ"; exit 1; fi
echo "baked twice, the same bytes:"; sed 's/^/    /' "$W/bake/$TAG-1/sha256.txt"
./target/debug/gm-tools content build > "$L/41-build-$TAG.log" 2>&1; tail -1 "$L/41-build-$TAG.log"
./target/debug/gm-tools content check --built assets/built/content > "$L/42-check-$TAG.log" 2>&1; tail -1 "$L/42-check-$TAG.log"
cargo test -q -p gm-tools --locked clips:: > "$L/43-tests-$TAG.log" 2>&1 || { tail -30 "$L/43-tests-$TAG.log"; exit 1; }
grep "test result" "$L/43-tests-$TAG.log" | sed 's/^/    /'
git add assets/content/anims.toml "${files[@]}" assets/built/content/clips.gmk assets/built/content/manifest.gmc \
  crates/gm-tools/src/clips.rs docs/MODELS.md "$@"
git commit -q -F "$MSG"
git log --oneline -1
git status --short | grep -v '^??' || true
