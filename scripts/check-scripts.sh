#!/usr/bin/env bash
# The scripts' own fault: under `set -o pipefail` the question `log | grep -q LINE` is
# answered "no" for a line that is there. `grep -q` leaves at the first match; whoever still
# writes into the pipe is ended by SIGPIPE; and the pipe's answer is the writer's 141. On a log
# of 56 KB with the line near its top that was 300 readings of 300 (2026-12-24, on a quiet
# machine; 7 and 16 of 300 with the line further down): gates were red over lines their own
# logs held. A substitution has no such answer: `grep -q LINE < <(log)`, or `<<<"$text"`.
#   scripts/check-scripts.sh [DIR]     fails on a script that asks through a pipe
#   scripts/check-scripts.sh --self-test
# (`| head -1` in a printed line or in `$(...)` as an argument asks nothing: it is left alone.
# As the last word of an assignment under `set -e` it ends the script: use `| sed -n 1p`.)
set -euo pipefail
cd "$(dirname "$0")/.."

asks_through_a_pipe() { # DIR: the lines, `file:line: text`
  local f
  while IFS= read -r f; do
    /usr/bin/grep -qE '^ *set .*pipefail' "$f" || continue
    /usr/bin/grep -nHE '[^|]\| *(/usr/bin/)?grep( +-[-a-zA-Z=0-9]+)* +(-[a-zA-Z]*q|--quiet|--silent)' "$f" \
      | /usr/bin/grep -vE '^[^:]+:[0-9]+: *#' || true
  done < <(find "$1" -name '*.sh' ! -name check-scripts.sh | sort)
}

if [[ "${1:-}" == --self-test ]]; then
  tmp="$(mktemp -d)"; trap 'rm -r "$tmp"' EXIT
  printf 'set -euo pipefail\nlog | grep -aq x && echo\nlog | /usr/bin/grep -i -q x\n# log | grep -q x\ngrep -q x < <(log)\nlog | grep -c x\n' >"$tmp/asks.sh"
  printf 'set -u\nlog | grep -q x\n' >"$tmp/no-pipefail.sh"
  found="$(asks_through_a_pipe "$tmp" | wc -l)"
  [[ "$found" == 2 ]] || { echo "check-scripts: self-test: $found lines found of 2"; exit 1; }
  # And that the fault is one: a long text with the line at its top.
  text="$(printf 'the line\n'; seq 1 200000)"
  if printf '%s\n' "$text" | grep -q 'the line'; then echo "check-scripts: self-test: this shell finds it through a pipe"; exit 1; fi
  grep -q 'the line' < <(printf '%s\n' "$text") || { echo "check-scripts: self-test: not found in a substitution"; exit 1; }
  echo "check-scripts: self-test ok"
  exit 0
fi

lines="$(asks_through_a_pipe "${1:-scripts}")"
if [[ -n "$lines" ]]; then
  echo "$lines"
  echo "check-scripts: \`... | grep -q\` under pipefail misses lines that are there: write \`grep -q LINE < <(...)\`"
  exit 1
fi
echo "check-scripts: no script asks a question through a pipe that ends early"
