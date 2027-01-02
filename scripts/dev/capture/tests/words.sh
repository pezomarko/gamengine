#!/usr/bin/env bash
# What take.sh refuses before it looks at a picture, in its own words (run by `take.sh test`).
set -euo pipefail
take="$(dirname "$(readlink -f "$0")")/../take.sh"
dir="$(mktemp -d "${TMPDIR:-/tmp}/gm-words.XXXXXX")"
trap 'find "$dir" -type f -delete; find "$dir" -depth -type d -empty -delete' EXIT
export GM_CAPTURE_DIR="$dir/none"
clip() { ffmpeg -nostdin -v error -y -f lavfi -i "testsrc2=size=$2:rate=$3:duration=0.5" "$dir/$1"; }
clip slow.mp4 180x320 30
clip lying.mp4 320x180 120
clip 20270102_030405.mp4 180x320 120
echo "no film" >"$dir/words.mp4"
bad=0
refuses() { # WORDS ARG...: take.sh ends with an error and says WORDS
  local words="$1" said
  shift
  if said="$("$take" "$@" 2>&1)"; then
    echo "not refused: $*" && bad=1
  elif [[ "$said" != *"$words"* ]]; then
    echo "refused in other words ($*): $said" && bad=1
  fi
}
refuses "Which blow is it?" import "$dir/slow.mp4"
refuses 'no blow "kick"' import --blow kick "$dir/slow.mp4"
refuses 'no weapon "spoon"' import --blow slam --weapon spoon "$dir/slow.mp4"
refuses "Whose skill is it?" import --blow slam --skill kick "$dir/slow.mp4"
refuses "A skill's word is" import --blow slam --weapon maul --skill 'a b' "$dir/slow.mp4"
refuses "Which skill is it?" keep --weapon maul "$dir/slow.mp4"
refuses "no video I can read" keep --weapon maul --skill kick "$dir/words.mp4"
refuses "--view is side or front" import --blow slam --view above "$dir/slow.mp4"
refuses "There is no such clip" import --blow slam "$dir/gone.mp4"
refuses "has 30 pictures a second" import --blow slam "$dir/slow.mp4"
refuses "hold the phone upright" import --blow slam "$dir/lying.mp4"
refuses "no video I can read" import --blow slam "$dir/words.mp4"
refuses "Until when?" body --from 3 "$dir/slow.mp4"
refuses "are seconds of the clip" body --to soon "$dir/slow.mp4"
refuses 'no weapon "spoon"' body --weapon spoon "$dir/slow.mp4"
refuses "Whose skill is it?" body --skill kick "$dir/slow.mp4"
refuses "has 30 pictures a second" body --from 1 --to 3 "$dir/slow.mp4"
refuses "Which take?" ship
refuses "There is no take in" ship "$dir"
refuses "longer than 60 letters" body --name "$(printf 'x%.0s' {1..61})" "$dir/20270102_030405.mp4"
mkdir "$dir/whole"
printf 'format = 2\nname = "x"\nframes = 2\n' >"$dir/whole/take.toml"
refuses "is not whole (take.toml says 2 frames, 0 are there)" ship "$dir/whole"
# The phone, played by a script: silent, then with two clips, of which the newer is slow.
mkdir "$dir/bin"
cat >"$dir/bin/adb" <<'ADB'
#!/usr/bin/env bash
case "$1 ${2:-}" in
  get-state*) [[ -n "${PHONE:-}" ]] ;;
  "shell ls"*) printf '%s\r\n' /sdcard/DCIM/Camera/20270102_030405.mp4 /sdcard/DCIM/Camera/20260101_000000.mp4 ;;
  "shell stat"*) stat -c %s "$PHONE" ;;
  pull*) [[ "$2" == /sdcard/DCIM/Camera/20270102_030405.mp4 ]] && cp "$PHONE" "$3" ;;
  *) echo "the phone was asked for more than reading: $*" >&2 && exit 1 ;;
esac
ADB
chmod +x "$dir/bin/adb"
PATH="$dir/bin:$PATH" refuses "The phone does not answer" import --blow slam
PATH="$dir/bin:$PATH" PHONE="$dir/slow.mp4" refuses "has 30 pictures a second" import --blow slam
cmp -s "$dir/slow.mp4" "$dir/none/clips/20270102_030405.mp4" || { echo "the newest clip was not copied" && bad=1; }
# Kept as film: under the skill's name, once, a slow one too; another clip never lands on it.
kept="$dir/none/clips/maul_kick-20270102-030405.mp4"
for _ in 1 2; do
  said="$(PATH="$dir/bin:$PATH" PHONE="$dir/slow.mp4" "$take" keep --weapon maul --skill kick)" || bad=1
  [[ "$said" == *"No take was made: "*"Note: This clip has 30 pictures a second"*"Film: $kept" ]] \
    || { echo "kept in other words: $said" && bad=1; }
  cmp -s "$dir/slow.mp4" "$kept" || { echo "the film was not kept" && bad=1; }
done
refuses "another film of that name already" keep --weapon maul --skill kick "$dir/20270102_030405.mp4"
cmp -s "$dir/slow.mp4" "$kept" || { echo "a film was written over" && bad=1; }
# His PC, played by a script: silent; then it answers and cannot call back.
cat >"$dir/bin/ssh" <<'SSH'
#!/usr/bin/env bash
case "${PC:-}:${*: -1}" in
  up:true) ;;
  up:echo*) echo 10.0.0.9 ;;
  up:"[ -f"*) exit 1 ;;
  *) exit 255 ;;
esac
SSH
printf '#!/bin/sh\necho copied >>"%s"\n' "$dir/copied" >"$dir/bin/rsync"
chmod +x "$dir/bin/ssh" "$dir/bin/rsync"
PATH="$dir/bin:$PATH" refuses "does not answer, or wants a password" tray-install x@y
PATH="$dir/bin:$PATH" PC=up refuses "cannot reach $(id -un)@10.0.0.9 over ssh without a password" tray-install x@y
PATH="$dir/bin:$PATH" PC=up refuses "There is no tray at" tray-remove x@y
[[ ! -e "$dir/copied" ]] || { echo "something was copied to a PC that cannot call back" && bad=1; }
# A take of the whole body: into takes/ there, once; one of that name stays as it is.
mkdir "$dir/whole/frames" "$dir/pc"
touch "$dir/whole/clip.gmk" "$dir/whole/body.npz" "$dir/whole/frames/0001.jpg" "$dir/whole/frames/0002.jpg"
# shellcheck disable=SC2016  # (The other script's own.)
printf '#!/usr/bin/env bash\ncd "%s" && exec bash -c "${*: -1}"\n' "$dir/pc" >"$dir/bin/ssh"
PATH="$dir/bin:$PATH" refuses "The pose bench is not at" ship "$dir/whole"
mkdir -p "$dir/pc/Downloads/gamengine-pose"
PATH="$dir/bin:$PATH" "$take" ship "$dir/whole" >/dev/null || { echo "a whole take was not shipped" && bad=1; }
echo mine >"$dir/pc/Downloads/gamengine-pose/takes/whole/marks.toml"
PATH="$dir/bin:$PATH" refuses "he has a take of that name already" ship "$dir/whole"
there="$(cd "$dir/pc/Downloads/gamengine-pose/takes" && find . -type f | sort | paste -sd' ')"
[[ "$there" == "./whole/clip.gmk ./whole/frames/0001.jpg ./whole/frames/0002.jpg ./whole/marks.toml ./whole/take.toml" ]] \
  || { echo "shipped otherwise: $there" && bad=1; }
((bad == 0)) && echo "the refusals: 29 of 29 in their words"
