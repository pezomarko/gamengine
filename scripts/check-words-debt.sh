#!/usr/bin/env bash
# The words' debt (docs/WORDS.md 6): crates/gm-client/src/words_debt.txt lists what the
# client's screens drew, the day the net went up, that no player should read. A layout test
# fails on a breach that is not a line of it; this script fails on a line of it that no
# test draws any more, so the file only shrinks.
#   scripts/check-words-debt.sh            compare what the tests draw with the file
#   scripts/check-words-debt.sh --write    rewrite the file from what the tests draw
#                                          (after deleting a screen's literals; never to
#                                          let a new one in: say why in the pull request)
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
DEBT=crates/gm-client/src/words_debt.txt
seen="$(mktemp)"; trap 'rm -f "$seen" "$seen.sorted"' EXIT
GM_WORDS_DEBT_OUT="$seen" cargo test -q -p gm-client --locked >/dev/null 2>&1 \
  || { echo "words-debt: the client's tests fail: run  cargo test -p gm-client  first"; exit 1; }
LC_ALL=C sort -u "$seen" >"$seen.sorted"
if [[ "${1:-}" == "--write" ]]; then
  cp "$seen.sorted" "$DEBT"
  echo "words-debt: $(wc -l <"$DEBT") lines written to $DEBT"
  exit 0
fi
stale="$(LC_ALL=C comm -23 <(LC_ALL=C sort -u "$DEBT") "$seen.sorted")"
fresh="$(LC_ALL=C comm -13 <(LC_ALL=C sort -u "$DEBT") "$seen.sorted")"
status=0
if [[ -n "$stale" ]]; then
  echo "words-debt: these lines of $DEBT are drawn by no test any more: delete them (or --write)"
  echo "$stale"; status=1
fi
if [[ -n "$fresh" ]]; then
  echo "words-debt: these are drawn and are not in $DEBT: take them from the words table"
  echo "$fresh"; status=1
fi
[[ $status == 0 ]] && echo "words-debt: $(wc -l <"$DEBT") lines, every one still drawn, nothing new"
exit $status
