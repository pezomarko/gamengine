#!/usr/bin/env bash
# AP9: one stage run on slot 32 and nowhere else, muted, from the effects' worktree.
#   stage-run.sh SCRIPT.ui OUTDIR NAME
# Refuses to start unless slot 32's settings file holds exactly one line `mute = true`;
# passes --sound-dump so that no sound device is opened at all (the dump goes to a file).
set -u
SLOT=32
R=the checkout-abilities-fx
SETTINGS="$HOME/.local/share/gamengine/stage/slot-$SLOT/settings.toml"
script="${1:?script}"; out="${2:?out dir}"; name="${3:?name}"
[[ -s "$SETTINGS" ]] || { echo "stage-run: no $SETTINGS"; exit 2; }
mutes="$(/usr/bin/grep -c '^[[:space:]]*mute' "$SETTINGS")"
if [[ "$mutes" != 1 ]] || ! /usr/bin/grep -Eq '^[[:space:]]*mute[[:space:]]*=[[:space:]]*true[[:space:]]*$' "$SETTINGS"; then
  echo "stage-run: $SETTINGS must hold exactly one line 'mute = true'; it holds:"; cat "$SETTINGS"; exit 2
fi
mkdir -p "$out"; out="$(cd "$out" && pwd)"
script="$(cd "$(dirname "$script")" && pwd)/$(basename "$script")"
echo "stage-run: $name script=$script out=$out; start $(date '+%T') load $(cut -d' ' -f1-3 /proc/loadavg); commit $(cd $R && git rev-parse --short=8 HEAD)"
source gamengine-teams/env.sh && cd "$R" && \
  scripts/dev/stage.sh run --slot $SLOT --script "$script" --out "$out" --name "$name" --timeout 900 -- --sound-dump "$out/$name.wav"
rc=$?
echo "stage-run: end $(date '+%T') load $(cut -d' ' -f1-3 /proc/loadavg) exit $rc"
/usr/bin/grep -a 'ui-script line\|net:' "$out/$name.log" | tail -4
exit $rc
