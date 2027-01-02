#!/usr/bin/env bash
# The land editor, in one command (docs/EDITOR.md): a zone of the land seen from above in a
# browser page on this machine, its things picked and read from the zone's tables, the land
# built from them, checked and played on a stage slot of its own.
#
#   scripts/dev/land-editor.sh [--slot S] [--zone NAME] [--sound] [--no-browser] [--handover DIR]
#                              [-- GM-EDITOR ARGS...]
#
# --slot S      the stage slot the play stack runs on (53; the page's port is 28000 + S)
# --zone NAME   the zone's inputs under assets/land (valley: Monastery Valley)
# --sound       the client Play opens may sound (muted otherwise: it is somebody's desktop)
# --no-browser  print the page's URL and do not open a browser on it
# --handover DIR  where "Hand over" writes its folders (target/editor/handover)
#
# The first time it builds what is missing in release (gm-editor, gm-tools, gm-hub, gm-server,
# gm-client: some minutes on a fresh checkout; seconds after a change) and says so. The stack
# needs Postgres' tools (initdb, pg_ctl, psql) on the PATH, as scripts/dev/land-stack.sh does.
set -u
R="$(cd "$(dirname "$0")/../.." && pwd)"
SLOT=53; ZONE=valley; SOUND=0; BROWSER=1; REST=(); HANDOVER=""
while [[ $# -gt 0 ]]; do
  case "$1" in
    --slot) SLOT="${2:?--slot needs a number}"; shift ;;
    --zone) ZONE="${2:?--zone needs a name}"; shift ;;
    --sound) SOUND=1 ;;
    --no-browser) BROWSER=0 ;;
    --handover) HANDOVER="${2:?--handover needs a directory}"; shift ;;
    --) shift; REST=("$@"); break ;;
    *) sed -n '2,16p' "$0"; exit 2 ;;
  esac
  shift
done
cd "$R" || exit 1
# What is missing is built; and when the checkout moved to another commit since the last
# build here (the editor's "newest main"), all six are built again, so that the game played
# is the commit's.
missing=()
for b in gm-editor gm-tools gm-hub gm-server gm-client gm-bot; do
  [[ -x "target/release/$b" ]] || missing+=("$b")
done
head="$(git rev-parse HEAD 2>/dev/null || echo none)"
built_at="$(cat target/editor/built-at 2>/dev/null || echo none)"
if [[ ${#missing[@]} -gt 0 || "$head" != "$built_at" ]]; then
  if [[ ${#missing[@]} -gt 0 ]]; then echo "land-editor: building ${missing[*]} in release (some minutes on a fresh checkout)"
  else echo "land-editor: the checkout is at another commit than the last build: building the six programs again (some minutes)"; fi
  cargo build --release --locked -p gm-editor -p gm-tools -p gm-hub -p gm-server -p gm-client -p gm-bot || { echo "land-editor: the build failed"; exit 1; }
  mkdir -p target/editor && echo "$head" >target/editor/built-at
fi
# (The editor's own binary follows the sources: built again when they are newer.)
if [[ -n "$(find crates/gm-editor -newer target/release/gm-editor -type f 2>/dev/null | head -1)" ]]; then
  echo "land-editor: the editor's sources changed: building it again"
  cargo build --release --locked -p gm-editor || exit 1
fi
sound=(); [[ "$SOUND" == 1 ]] && sound=(--sound)
[[ -n "$HANDOVER" ]] && REST=(--handover "$HANDOVER" "${REST[@]}")
# When this script ends (Ctrl+C, a closed terminal), the editor's stack on the slot is stopped
# whole: the hub and the zones die with the editor, and the slot's Postgres would stay behind.
# The stop belongs only to the start that owns the running editor: it is armed once the editor
# has its page, so that a second start by mistake (refused: the port is taken) does not stop
# the first one's stack and game.
stop_stack() {
  trap - INT TERM EXIT
  [[ -n "${EDITOR_PID:-}" ]] && kill "$EDITOR_PID" 2>/dev/null
  if scripts/dev/land-stack.sh status --slot "$SLOT" 2>/dev/null | /usr/bin/grep -q 'postgres: up'; then
    echo "land-editor: stopping the stack on slot $SLOT"
    scripts/dev/land-stack.sh stop --slot "$SLOT" >/dev/null 2>&1
  fi
}
mkdir -p target/editor
EDITOR_LOG="target/editor/editor-$SLOT.log"
: >"$EDITOR_LOG"
target/release/gm-editor --root "$R" --zone "$ZONE" --slot "$SLOT" "${sound[@]}" "${REST[@]}" >"$EDITOR_LOG" 2>&1 &
EDITOR_PID=$!
# The page's line, or the editor's end (a refused start: its words are printed, nothing stopped).
url=""
for _ in $(seq 1 600); do
  url="$(sed -n 's/.*the page is //p' "$EDITOR_LOG" | head -1)"
  [[ -n "$url" ]] && break
  if ! kill -0 "$EDITOR_PID" 2>/dev/null; then cat "$EDITOR_LOG"; exit 1; fi
  sleep 0.1
done
trap stop_stack INT TERM EXIT
tail -n +1 -f --pid="$EDITOR_PID" "$EDITOR_LOG" &
if [[ "$BROWSER" == 1 && -n "$url" ]]; then
  if command -v xdg-open >/dev/null; then xdg-open "$url" >/dev/null 2>&1 &
  else echo "land-editor: open $url in a browser"; fi
fi
wait "$EDITOR_PID"
