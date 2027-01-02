#!/usr/bin/env bash
# The land editor, in one command (docs/EDITOR.md): a zone of the land seen from above in a
# browser page on this machine, its things picked and read from the zone's tables, the land
# built from them, checked and played on a stage slot of its own.
#
#   scripts/dev/land-editor.sh [--slot S] [--zone NAME] [--sound] [--no-browser] [-- GM-EDITOR ARGS...]
#
# --slot S      the stage slot the play stack runs on (53; the page's port is 28000 + S)
# --zone NAME   the zone's inputs under assets/land (valley: Monastery Valley)
# --sound       the client Play opens may sound (muted otherwise: it is somebody's desktop)
# --no-browser  print the page's URL and do not open a browser on it
#
# The first time it builds what is missing in release (gm-editor, gm-tools, gm-hub, gm-server,
# gm-client: some minutes on a fresh checkout; seconds after a change) and says so. The stack
# needs Postgres' tools (initdb, pg_ctl, psql) on the PATH, as scripts/dev/land-stack.sh does.
set -u
R="$(cd "$(dirname "$0")/../.." && pwd)"
SLOT=53; ZONE=valley; SOUND=0; BROWSER=1; REST=()
while [[ $# -gt 0 ]]; do
  case "$1" in
    --slot) SLOT="${2:?--slot needs a number}"; shift ;;
    --zone) ZONE="${2:?--zone needs a name}"; shift ;;
    --sound) SOUND=1 ;;
    --no-browser) BROWSER=0 ;;
    --) shift; REST=("$@"); break ;;
    *) sed -n '2,16p' "$0"; exit 2 ;;
  esac
  shift
done
cd "$R" || exit 1
missing=()
for b in gm-editor gm-tools gm-hub gm-server gm-client gm-bot; do
  [[ -x "target/release/$b" ]] || missing+=("$b")
done
if [[ ${#missing[@]} -gt 0 ]]; then
  echo "land-editor: building ${missing[*]} in release (some minutes on a fresh checkout)"
  args=(); for b in "${missing[@]}"; do args+=(-p "$b"); done
  cargo build --release --locked "${args[@]}" || { echo "land-editor: the build failed"; exit 1; }
fi
# (The editor's own binary follows the sources: built again when they are newer.)
if [[ -n "$(find crates/gm-editor -newer target/release/gm-editor -type f 2>/dev/null | head -1)" ]]; then
  echo "land-editor: the editor's sources changed: building it again"
  cargo build --release --locked -p gm-editor || exit 1
fi
sound=(); [[ "$SOUND" == 1 ]] && sound=(--sound)
# When this script ends (Ctrl+C, a closed terminal), the editor's stack on the slot is stopped
# whole: the hub and the zones die with the editor, and the slot's Postgres would stay behind.
stop_stack() {
  trap - INT TERM EXIT
  [[ -n "${EDITOR_PID:-}" ]] && kill "$EDITOR_PID" 2>/dev/null
  if scripts/dev/land-stack.sh status --slot "$SLOT" 2>/dev/null | /usr/bin/grep -q 'postgres: up'; then
    echo "land-editor: stopping the stack on slot $SLOT"
    scripts/dev/land-stack.sh stop --slot "$SLOT" >/dev/null 2>&1
  fi
}
trap stop_stack INT TERM EXIT
# The URL is read from the first line the editor prints, and a browser opened on it.
open_on_url() {
  local line
  while IFS= read -r line; do
    echo "$line"
    if [[ "$BROWSER" == 1 && "$line" == *"the page is http://"* ]]; then
      url="${line#*the page is }"
      if command -v xdg-open >/dev/null; then xdg-open "$url" >/dev/null 2>&1 &
      else echo "land-editor: open $url in a browser"; fi
      BROWSER=0
    fi
  done
}
target/release/gm-editor --root "$R" --zone "$ZONE" --slot "$SLOT" "${sound[@]}" "${REST[@]}" > >(open_on_url) 2>&1 &
EDITOR_PID=$!
wait "$EDITOR_PID"
