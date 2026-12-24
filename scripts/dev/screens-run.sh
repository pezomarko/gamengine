#!/usr/bin/env bash
# Every screen of the redesign beside its mockup, at the sizes the plan names, with the
# contrast of every text measured on the picture (docs/CLIENT.md 9.1).
#
#   scripts/dev/screens-run.sh --slot S --out DIR [--bin DIR] [--mockups DIR]
#                              [--sizes "1920x1080 1280x720"] [--mode action|rpg|fps]
#                              [--body KEY] [--strict] [--keep]
#
# The slot's stage must be up (scripts/dev/stage.sh up --slot S ...). For each size the
# journey is run (scripts/dev/stage.sh journey) into DIR/WxH; then, by
# scripts/dev/screens/map.conf, each mockup is laid beside the picture that shows its
# screen (DIR/side/MOCKUP-WxH.jpg, one sheet a size in DIR/side-WxH.jpg), and
# scripts/dev/contrast-probe.py reads every mapped picture by the record the client left
# beside it (DIR/contrast-WxH.txt).
#
# It ends in an error when a journey fails. With --strict it also does when a mockup has
# no picture yet or a text is under 4.5 to 1: the state the last screen's merge is held to.
# --keep: the journeys of DIR are not run again (the pictures there are laid out anew).
set -uo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
SLOT=""; OUT=""; BIN=""; SIZES="1920x1080 1280x720"; MODE=action; BODY=""; STRICT=0; KEEP=0
MOCKUPS="${GM_MOCKUPS:-/mnt/nvme/gm-build/campaign/specs/ui-mockups}"
die() { echo "screens-run: $*" >&2; exit 2; }
while [[ $# -gt 0 ]]; do
  case "$1" in
    --slot) SLOT="${2:?}"; shift ;;
    --out) OUT="${2:?}"; shift ;;
    --bin) BIN="${2:?}"; shift ;;
    --mockups) MOCKUPS="${2:?}"; shift ;;
    --sizes) SIZES="${2:?}"; shift ;;
    --mode) MODE="${2:?}"; shift ;;
    --body) BODY="${2:?}"; shift ;;
    --strict) STRICT=1 ;;
    --keep) KEEP=1 ;;
    *) die "unknown argument $1 (see the head of $0)" ;;
  esac
  shift
done
[[ -n "$OUT" ]] || die "--out DIR is needed"
[[ $KEEP == 1 || -n "$SLOT" ]] || die "--slot S is needed"
[[ -d "$MOCKUPS" ]] || die "no mockups in $MOCKUPS (--mockups DIR)"
mkdir -p "$OUT" || die "cannot make $OUT"
OUT="$(cd "$OUT" && pwd)"
status=0
for size in $SIZES; do
  [[ "$size" =~ ^[0-9]+x[0-9]+$ ]] || die "--sizes expects WxH ..."
  if [[ $KEEP == 0 ]]; then
    args=(journey --slot "$SLOT" --out "$OUT/$size" --size "$size" --mode "$MODE")
    [[ -n "$BIN" ]] && args+=(--bin "$BIN")
    [[ -n "$BODY" ]] && args+=(--body "$BODY")
    echo "screens-run: the journey at $size"
    "$ROOT/scripts/dev/stage.sh" "${args[@]}" || { echo "screens-run: the journey at $size failed"; status=1; }
  fi
  python3 "$ROOT/scripts/dev/screens/side.py" "$ROOT/scripts/dev/screens/map.conf" "$MOCKUPS" "$OUT" "$size" \
    >"$OUT/mapped-$size.txt" || { [[ $STRICT == 1 ]] && status=1; }
  /usr/bin/grep -v '^shot ' "$OUT/mapped-$size.txt"
  shots=()
  while read -r _ s; do shots+=("$s"); done < <(/usr/bin/grep '^shot ' "$OUT/mapped-$size.txt")
  if [[ ${#shots[@]} -gt 0 ]]; then
    python3 "$ROOT/scripts/dev/contrast-probe.py" "${shots[@]}" >"$OUT/contrast-$size.txt"
    rc=$?
    tail -n "${#shots[@]}" "$OUT/contrast-$size.txt"
    echo "screens-run: every text under 4.5 to 1 is in $OUT/contrast-$size.txt"
    [[ $rc != 0 && $STRICT == 1 ]] && status=1
  fi
done
exit $status
