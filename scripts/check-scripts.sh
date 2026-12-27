#!/usr/bin/env bash
# The scripts' own fault: under `set -o pipefail` the question `log | grep -q LINE` is
# answered "no" for a line that is there. `grep -q` leaves at the first match; whoever still
# writes into the pipe is ended by SIGPIPE; and the pipe's answer is the writer's 141. On a log
# of 56 KB with the line near its top that was 300 readings of 300 (2026-12-24, on a quiet
# machine; 7 and 16 of 300 with the line further down): gates were red over lines their own
# logs held. A substitution has no such answer: `grep -q LINE < <(log)`, or `<<<"$text"`.
# And their second: a port drawn by chance alone (`20000 + RANDOM % 20000`), which another
# program may hold: `draw_ports` of scripts/ports.sh asks first (2026-12-26).
#   scripts/check-scripts.sh [DIR]     fails on a script that does either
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

draws_by_chance() { # DIR: the lines, `file:line: text`
  find "$1" -name '*.sh' ! -name check-scripts.sh ! -name ports.sh -print0 | sort -z \
    | xargs -0 -r /usr/bin/grep -nHE '[0-9]{4,} *\+ *\$?RANDOM' | /usr/bin/grep -vE '^[^:]+:[0-9]+: *#' || true
}

# 200 draws among twelve ports of which others hold four (TCP and UDP, one address and all):
# not one of the four may come out, alone or inside a row, and with no row left it must fail.
ports_self_test() {
  local held n p row
  coproc HOLDER { exec python3 -c '
import socket, sys
for first in range(21000, 31000, 12):
    held = []
    try:
        for i, kind, at in ((2, "STREAM", "127.0.0.1"), (5, "DGRAM", "127.0.0.1"), (8, "STREAM", ""), (11, "DGRAM", "")):
            s = socket.socket(socket.AF_INET, getattr(socket, "SOCK_" + kind)); held.append(s)
            s.bind((at, first + i))
            if kind == "STREAM": s.listen()
        break
    except OSError:
        pass
print(first, flush=True); sys.stdin.read()'; }
  read -r PORTS_FROM <&"${HOLDER[0]}"; PORTS_TO=$((PORTS_FROM + 11))
  for n in $(seq 1 200); do
    PORTS_DRAWN=" "; row=$((1 + n % 2)); draw_ports p "$row"
    for held in 2 5 8 11; do
      if ((p <= PORTS_FROM + held && PORTS_FROM + held < p + row)); then
        echo "check-scripts: self-test: draw $n handed out $((PORTS_FROM + held)), which is held"; exit 1
      fi
    done
  done
  # What this run has drawn is taken too, before it listens there.
  PORTS_DRAWN=" "; draw_ports p 2; draw_ports n 2
  [[ "$p" != "$n" ]] || { echo "check-scripts: self-test: $p was drawn twice"; exit 1; }
  if (draw_ports p 3) >/dev/null; then echo "check-scripts: self-test: three in a row where there are two"; exit 1; fi
  kill "$HOLDER_PID"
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
  printf 'port=$((20000 + RANDOM %% 20000))\n# 20000 + RANDOM %% 20000\ndraw_ports port\nsleep $((RANDOM %% 3))\n' >"$tmp/draws.sh"
  found="$(draws_by_chance "$tmp" | wc -l)"
  [[ "$found" == 1 ]] || { echo "check-scripts: self-test: $found draws found of 1"; exit 1; }
  # shellcheck source=scripts/ports.sh
  . scripts/ports.sh
  ports_self_test
  echo "check-scripts: self-test ok"
  exit 0
fi

lines="$(asks_through_a_pipe "${1:-scripts}")"
if [[ -n "$lines" ]]; then
  echo "$lines"
  echo "check-scripts: \`... | grep -q\` under pipefail misses lines that are there: write \`grep -q LINE < <(...)\`"
  exit 1
fi
lines="$(draws_by_chance "${1:-scripts}")"
if [[ -n "$lines" ]]; then
  echo "$lines"
  echo "check-scripts: a port drawn by chance may be another program's: source scripts/ports.sh and write \`draw_ports NAME [N]\`"
  exit 1
fi
echo "check-scripts: no script asks a question through a pipe that ends early, or draws a port it has not asked for"
