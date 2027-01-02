#!/usr/bin/env bash
# One command from a clip on the phone to a take in the pose bench (docs/BUILDING.md, "Filmed takes").
#   take.sh import --blow NAME [--view side|front] [--weapon KEY [--skill KEY]] [--name "..."] [--force] [CLIP]
#       NAME: a [blow.NAME] of grips.toml (overhead, slam, sweep, thrust, pommel). No CLIP: the
#       newest video on the phone (adb, read only). It cuts the clip to its movements (one take
#       each), follows the body and the pipe's marks in those only, fits the row, and says what it did.
#       With --skill (an ability's key) the take is named WEAPON_SKILL (greataxe_parry).
#   take.sh keep --weapon KEY --skill KEY [CLIP]
#       the clip kept as film under that name in clips/, no take: for a skill that has no weapon's path.
#   take.sh body [--from S --to S] [--weapon KEY [--skill KEY]] [--name "..."] [CLIP]
#       a take of the whole body with what he holds (format 2): his movement as a clip of the game (30
#       frames a second, 21 bones) and the film beside it. Any skill: a blow, a turn, a kick, a parry.
#       --from and --to: seconds of the clip, half a second of standing still first; without them the
#       movements are searched, one take each.
#   take.sh ship DIR [USER@HOST] [--over]
#       a take to the pose bench on his PC (default pezo@192.168.1.41). One of the whole body goes into
#       takes/ beside his tables, and nothing that is there is touched. A weapon's path: with `play.sh pose-take`
#       where the tree has it ($GM_PLAY names another tree's play.sh), else as filmed-grips.toml and filmed-anims.toml beside his own tables,
#       which are never touched. --over: also over filmed tables somebody has saved into since.
#   take.sh tray-install [USER@HOST]
#       an icon in the panel of his PC that does all of this without a terminal: the phone's newest
#       clip (the phone at his PC or at this one) to a take in his bench. It starts with his login.
#       Again: the newer program over the old, and the menu's list (skills.txt) made anew from this
#       tree's tables; his own lines (my-skills.txt) are kept. tray-remove [USER@HOST] undoes it.
#   take.sh cam2 check | record start | record stop | status
#       the second camera (an IP camera; its login in ~/.config/gamengine/cam2.env: HOST=, USER=, PASS=):
#       does it answer and what does it send; its film kept as it comes, in pieces, in cam2/, at most
#       6 GB ($GM_CAM2_GB), the oldest goes first.
#   take.sh cam2 sync CLIP|TAKE
#       its film of a clip's seconds, found and put in time with the phone's by what both saw, into the
#       takes of that clip: cam2.mkv, sync.toml, both.jpg and both.mp4 to look at. import and body do
#       this themselves.
#   take.sh test       the tests (no phone, no footage)
# Clips and takes lie in $GM_CAPTURE_DIR (clips/, takes/), never in the repo. Needs docker, ffmpeg.
set -euo pipefail
HERE="$(cd "$(dirname "$(readlink -f "$0")")" && pwd)"
REPO="$(cd "$HERE/../../.." && pwd)"
HOME_OF="${GM_CAPTURE_DIR:-/mnt/nvme/gm-build/campaign}"
CACHE="${XDG_CACHE_HOME:-$HOME/.cache}/gm-capture"
MODEL=pose_landmarker_heavy.task
MODEL_URL="https://storage.googleapis.com/mediapipe-models/pose_landmarker/pose_landmarker_heavy/float16/1/$MODEL"
MODEL_SUM=64437af838a65d18e5ba7a0d39b465540069bc8aae8308de3e318aad31fcbc7b
GRIPS="$REPO/assets/content/grips.toml"
LEAST_FPS=100
IMAGE="gm-capture:$(sha256sum "$HERE/Dockerfile" | cut -c1-12)"
WORK=""

no() { echo "$*" >&2; exit 1; }

done_with_work() { # the pictures of the work go; nothing in it is a folder
  [[ -n "$WORK" && -d "$WORK" ]] || return 0
  find "$WORK" -maxdepth 1 -type f -delete
  rmdir "$WORK"
}

ready() { # the image and the body model, once
  if ! docker image inspect "$IMAGE" >/dev/null 2>&1; then
    echo "Building the reader's image, once (about a minute) ..."
    docker build -q -t "$IMAGE" "$HERE" >/dev/null || no "The reader's image could not be built."
  fi
  mkdir -p "$CACHE"
  if [[ ! -f "$CACHE/$MODEL" ]]; then
    echo "Fetching the body model, once (30 MB) ..."
    curl -sSf -o "$CACHE/$MODEL.part" "$MODEL_URL" || no "The body model could not be fetched."
    echo "$MODEL_SUM  $CACHE/$MODEL.part" | sha256sum -c --quiet >/dev/null 2>&1 \
      || no "The body model that came is not the one this was made with ($CACHE/$MODEL.part)."
    mv "$CACHE/$MODEL.part" "$CACHE/$MODEL"
  fi
}

# The reader has no network and sees the work, the takes and the row, nothing else.
reader() { # ARG...: read.py's; its own words come through, what its libraries say goes to a log
  local mounts=(-v "$WORK:/work" -v "$HERE:/capture:ro" -v "$CACHE:/model:ro" -v "$GRIPS:/grips.toml:ro")
  [[ -z "${TAKES:-}" ]] || mounts+=(-v "$TAKES:/takes")
  [[ -z "${ART:-}" ]] || mounts+=(-v "$ART:/art:ro")
  [[ -z "${TAKE:-}" ]] || mounts+=(-v "$TAKE:/take:ro")
  docker run --rm -i --init --network none -u "$(id -u):$(id -g)" "${mounts[@]}" \
    -e PYTHONDONTWRITEBYTECODE=1 -e MPLCONFIGDIR=/tmp -e OPENBLAS_NUM_THREADS=1 "$IMAGE" \
    python "/capture/${READS:-read.py}" "$@" 2>"$WORK/reader.log" && return
  local code=$?
  [[ $code == 3 || $code == 4 ]] || { echo "The reader broke off:" >&2; tail -n 5 "$WORK/reader.log" >&2; }
  return "$code"
}

newest_clip() { # -> CLIP: the phone's newest video, copied to clips/ (nothing is written there)
  local on_phone size have
  command -v adb >/dev/null || no "adb is not installed: name the clip's file instead."
  adb get-state >/dev/null 2>&1 \
    || no "The phone does not answer. Is the cable in, is USB debugging allowed on its screen?"
  on_phone="$(adb shell 'ls -t /sdcard/DCIM/Camera/*.mp4 2>/dev/null' </dev/null | tr -d '\r' | sed -n 1p)"
  [[ -n "$on_phone" ]] || no "There is no video in the phone's camera folder."
  [[ "$on_phone" =~ ^/sdcard/DCIM/Camera/[A-Za-z0-9_.-]+$ ]] || no "A clip's name I do not read: $on_phone"
  size="$(adb shell "stat -c %s '$on_phone'" </dev/null | tr -d '\r')"
  mkdir -p "$HOME_OF/clips"
  CLIP="$HOME_OF/clips/${on_phone##*/}"
  have="$(stat -c %s "$CLIP" 2>/dev/null || true)"
  if [[ "$have" != "$size" ]]; then
    adb pull "$on_phone" "$CLIP.part" >/dev/null || no "The clip could not be copied from the phone."
    mv "$CLIP.part" "$CLIP"
  fi
  echo "The phone's newest clip: ${on_phone##*/}"
}

look_at() { # the clip's numbers -> FPS; the refusals that need no picture
  local rate wide tall turned
  rate="$(ffprobe -v error -select_streams v:0 -show_entries stream=avg_frame_rate -of csv=p=0 "$CLIP" | tr -d ', \r' | sed -n 1p)" \
    || no "This file is no video I can read: $CLIP"
  [[ "$rate" == */* ]] || no "This file is no video I can read: $CLIP"
  FPS="$(awk -F/ '{ f = $2 ? $1 / $2 : 0; r = int(f + 0.5); d = f - r; if (d < 0) d = -d; print (d < 0.5 ? r : f) }' <<<"$rate")"
  if awk -v f="$FPS" -v l="$LEAST_FPS" 'BEGIN { exit !(f < l) }'; then
    no "Not imported. This clip has $FPS pictures a second and a blow needs $LEAST_FPS: the pipe is a smear between two of them. On the phone: Camera, More, Pro Video, FHD 120, shutter 1/500."
  fi
  IFS=, read -r wide tall < <(ffprobe -v error -select_streams v:0 -show_entries stream=width,height -of csv=p=0 "$CLIP")
  tall="${tall%%,*}"
  turned="$(ffprobe -v error -select_streams v:0 -show_entries stream_side_data=rotation -of csv=p=0 "$CLIP" | tr -d ', \r' | sed -n '/./{p;q}')"
  case "${turned:-0}" in 90 | -90 | 270 | -270) turned="$wide" wide="$tall" tall="$turned" ;; esac
  ((tall * 9 == wide * 16)) \
    || no "Not imported. The picture is $wide by $tall: hold the phone upright (9 by 16), so the raised pipe is in it."
}

known_weapon() { # KEY
  /usr/bin/grep -qFx "[prop.$1]" "$GRIPS" \
    || no "The game has no weapon \"$1\". It has: $(sed -n 's/^\[prop\.\([a-z0-9_]*\)\]$/\1/p' "$GRIPS" | paste -sd' ')"
}

known_skill() { # KEY WEAPON: a word of the game's sort (a skill that is planned may be filmed too)
  [[ "$1" =~ ^[a-z0-9_]+$ ]] || no "A skill's word is small letters, digits and _, not \"$1\"."
  [[ -n "$2" ]] || no "Whose skill is it? --skill needs --weapon beside it."
}

shot_at() { # CLIP -> DATE, 20261228-184815: by its name, else by its file
  if [[ "${1##*/}" =~ (20[0-9]{6})_([0-9]{6}) ]]; then
    DATE="${BASH_REMATCH[1]}-${BASH_REMATCH[2]}"
  else
    DATE="$(date -r "$1" +%Y%m%d-%H%M%S)"
  fi
}

keep() {
  local weapon="" skill="" to why
  CLIP=""
  while (($#)); do
    case "$1" in
      --weapon | --skill)
        (($# > 1)) || no "$1 needs a word after it."
        printf -v "${1#--}" %s "$2"
        shift 2
        ;;
      -*) no "I do not know $1. take.sh keep --weapon KEY --skill KEY [CLIP]" ;;
      *) [[ -z "$CLIP" ]] || no "One clip at a time: $CLIP, and $1?" && CLIP="$1" && shift ;;
    esac
  done
  [[ -n "$weapon" && -n "$skill" ]] || no "Which skill is it? take.sh keep --weapon KEY --skill KEY [CLIP]"
  known_weapon "$weapon"
  known_skill "$skill" "$weapon"
  if [[ -z "$CLIP" ]]; then newest_clip; fi
  [[ -f "$CLIP" ]] || no "There is no such clip: $CLIP"
  why="$(look_at 2>&1)" || [[ "$why" == "Not imported. "* ]] || no "$why"
  shot_at "$CLIP"
  to="$HOME_OF/clips/${weapon}_$skill-$DATE.mp4"
  mkdir -p "$HOME_OF/clips"
  if [[ ! -e "$to" ]]; then
    # (A second name of the one file: a clip has some hundred megabytes. A copy from another disk.)
    ln "$(readlink -f "$CLIP")" "$to" 2>/dev/null || { cp "$CLIP" "$to.part" && mv "$to.part" "$to"; } \
      || no "The clip could not be kept as $to."
  elif ! cmp -s "$CLIP" "$to"; then
    no "There is another film of that name already: $to"
  fi
  echo "No take was made: the game plays ${weapon}_$skill by the body's own clip, and only a weapon's path can be read from a film yet. Your clip is kept as film on the dev box."
  [[ -z "$why" ]] || echo "Note: ${why#Not imported. }"
  echo "Film: $to"
}

film() { # ARG...: ffmpeg, its decoder on the graphics chip where there is one
  local fast=()
  [[ -e /dev/dri/renderD128 && -z "${GM_CAPTURE_SOFT:-}" ]] && fast=(-hwaccel vaapi)
  ffmpeg -nostdin -v error -y "${fast[@]}" "$@" 2>>"$WORK/film.log" && return
  ((${#fast[@]})) && ffmpeg -nostdin -v error -y "$@" 2>>"$WORK/film.log" && return
  tail -n 3 "$WORK/film.log" >&2
  no "The clip could not be read by ffmpeg."
}

pictures() { # CUT-ARG...: a work folder with the pictures of the clip's movements
  ready
  mkdir -p "$TAKES"
  WORK="$(mktemp -d "${TMPDIR:-/tmp}/gm-take.XXXXXX")"
  trap done_with_work EXIT
  ffprobe -v error -select_streams v:0 -show_entries packet=pts_time -of csv=p=0 "$CLIP" >"$WORK/times.txt"
  film -i "$CLIP" -filter_complex \
    "split[a][b];[a]scale=180:320:flags=area,format=gray[s];[b]select='not(mod(n,30))',scale=540:960:flags=area,format=yuvj444p[p]" \
    -map "[s]" -fps_mode passthrough -f rawvideo "$WORK/small.raw" \
    -map "[p]" -fps_mode passthrough -q:v 2 "$WORK/probe%04d.jpg"
  reader cut --fps "$FPS" "$@" || exit $?
  local from long k=0
  while read -r from long; do
    film -ss "$from" -i "$CLIP" -t "$long" -vf scale=540:960:flags=area,format=yuvj444p \
      -fps_mode passthrough -q:v 2 "$WORK/cut$(printf %02d "$k")-%04d.jpg"
    k=$((k + 1))
  done <"$WORK/cuts.txt"
}

import() {
  local blow="" view="" weapon="" skill="" name="" force="" stem began
  CLIP=""
  while (($#)); do
    case "$1" in
      --blow | --view | --weapon | --skill | --name)
        (($# > 1)) || no "$1 needs a word after it."
        printf -v "${1#--}" %s "$2"
        shift 2
        ;;
      --force) force=1 && shift ;;
      -*) no "I do not know $1. take.sh import --blow NAME [--view side|front] [--weapon KEY [--skill KEY]] [--name \"...\"] [--force] [CLIP]" ;;
      *) [[ -z "$CLIP" ]] || no "One clip at a time: $CLIP, and $1?" && CLIP="$1" && shift ;;
    esac
  done
  began="$(date +%s%N)"
  local blows
  blows="$(sed -n 's/^\[blow\.\([a-z0-9_]*\)\]$/\1/p' "$GRIPS" | paste -sd' ')"
  [[ -n "$blow" ]] || no "Which blow is it? --blow with one of: $blows"
  [[ " $blows " == *" $blow "* ]] || no "The game has no blow \"$blow\". It has: $blows"
  [[ -z "$view" || "$view" == side || "$view" == front ]] || no "--view is side or front, not \"$view\"."
  [[ -z "$weapon" ]] || known_weapon "$weapon"
  [[ -z "$skill" ]] || known_skill "$skill" "$weapon"
  ((${#name} <= 60)) || no "The name is longer than 60 letters."
  if [[ -z "$CLIP" ]]; then newest_clip; fi
  [[ -f "$CLIP" ]] || no "There is no such clip: $CLIP"
  look_at
  stem="${CLIP##*/}"
  shot_at "$CLIP"
  if [[ -z "$name" ]]; then
    name="$(LC_ALL=C date -d "${DATE%-*}" "+%-d %b") ${DATE:9:2}:${DATE:11:2}"
    if [[ -n "$skill" ]]; then name="${weapon}_$skill, $name"; else name="${blow^}, filmed $name"; fi
  fi
  TAKES="$HOME_OF/takes"
  pictures
  local args=(--fps "$FPS" --blow "$blow" --name "$name" --date "$DATE" --clip "$stem" --takes-name "$TAKES")
  [[ -z "$view" ]] || args+=(--view "$view")
  [[ -z "$weapon" ]] || args+=(--weapon "$weapon")
  [[ -z "$skill" ]] || args+=(--skill "$skill")
  [[ -z "$force" ]] || args+=(--force)
  reader fit "${args[@]}" || exit $?
  beside
  awk -v ns="$(($(date +%s%N) - began))" -v me="$HERE/take.sh" 'BEGIN { printf "Done in %.0f seconds. To his PC: %s ship TAKE\n", ns / 1e9, me }'
}

body() {
  local from="" to="" weapon="" skill="" name="" stem began
  CLIP=""
  while (($#)); do
    case "$1" in
      --from | --to | --weapon | --skill | --name)
        (($# > 1)) || no "$1 needs a word after it."
        printf -v "${1#--}" %s "$2"
        shift 2
        ;;
      -*) no "I do not know $1. take.sh body [--from S --to S] [--weapon KEY [--skill KEY]] [--name \"...\"] [CLIP]" ;;
      *) [[ -z "$CLIP" ]] || no "One clip at a time: $CLIP, and $1?" && CLIP="$1" && shift ;;
    esac
  done
  began="$(date +%s%N)"
  local s
  for s in "$from" "$to"; do
    [[ -z "$s" || "$s" =~ ^[0-9]+([.][0-9]+)?$ ]] || no "--from and --to are seconds of the clip (12.5), not \"$s\"."
  done
  [[ -z "$from" || -n "$to" ]] || no "Until when? --from needs --to beside it."
  [[ -z "$weapon" ]] || known_weapon "$weapon"
  [[ -z "$skill" ]] || known_skill "$skill" "$weapon"
  if [[ -z "$CLIP" ]]; then newest_clip; fi
  [[ -f "$CLIP" ]] || no "There is no such clip: $CLIP"
  look_at
  stem="${CLIP##*/}"
  shot_at "$CLIP"
  ((${#name} <= 60)) || no "The name is longer than 60 letters."
  if [[ -z "$name" ]]; then
    name="$weapon${skill:+_$skill}"
    name="${name:-body}, $(LC_ALL=C date -d "${DATE%-*}" "+%-d %b") ${DATE:9:2}:${DATE:11:2}"
  fi
  TAKES="$HOME_OF/takes"
  ART="$REPO/scripts/art"
  local span=(--steps --early 0.4) # he is measured while he stands still before it
  [[ -z "$to" ]] || span+=(--from "${from:-0}" --to "$to")
  pictures "${span[@]}"
  local args=(--fps "$FPS" --name "$name" --date "$DATE" --clip "$stem" --takes-name "$TAKES")
  [[ -z "$weapon" ]] || args+=(--weapon "$weapon")
  [[ -z "$skill" ]] || args+=(--skill "$skill")
  reader body "${args[@]}" || exit $?
  beside
  awk -v ns="$(($(date +%s%N) - began))" -v me="$HERE/take.sh" 'BEGIN { printf "Done in %.0f seconds. To his PC: %s ship TAKE\n", ns / 1e9, me }'
}

cam2() { # the second camera: cam2.py's own, and its film laid into takes
  [[ "${1:-}" == sync ]] || exec python3 -B "$HERE/cam2.py" "$@"
  (($# > 1)) || no "Which one? take.sh cam2 sync CLIP or TAKE"
  local into clip said
  said="$(python3 -B "$HERE/cam2.py" what "$2")" || exit $?
  mapfile -t into <<<"$said"
  clip="${into[0]}"
  (($# == 2)) || into=("$clip" "${@:3}") # (the clip, and the takes of it that are meant)
  ready
  second_film "$clip" "${into[@]:1}"
}

second_film() { # CLIP FOLDER...: the second camera's film of the clip, into each folder
  local clip="$1" into READS=sync.py
  shift
  WORK="$(mktemp -d "${TMPDIR:-/tmp}/gm-take.XXXXXX")"
  trap done_with_work EXIT
  python3 -B "$HERE/cam2.py" find "$clip" "$WORK" || exit $?
  reader time </dev/null || exit $?
  for into in "$@"; do
    python3 -B "$HERE/cam2.py" lay "$into" "$clip" "$WORK" || exit $?
    reader show </dev/null | ffmpeg -nostdin -v error -y -f image2pipe -c:v mjpeg -framerate 30 -i pipe:0 \
      -c:v libx264 -preset veryfast -crf 25 -pix_fmt yuv420p -movflags +faststart "$into/.both.part.mp4" 2>>"$WORK/film.log" \
      || no "The two films could not be drawn side by side."
    mv "$into/.both.part.mp4" "$into/both.mp4"
    mv "$WORK/both.jpg" "$into/both.jpg"
    echo "Look at it: $into/both.jpg and both.mp4. At the cut the weapon must be at the same place in both."
  done
}

beside() { # after an import, one line on the second camera; never a reason for it to fail
  local made=() t said
  while IFS= read -r t; do made+=("${t%/take.toml}"); done < <(find "$TAKES" -mindepth 2 -maxdepth 2 -name take.toml -newer "$WORK/times.txt" ! -path '*/.*')
  ((${#made[@]})) || return 0
  if [[ ! -d "$HOME_OF/cam2" ]]; then
    echo "second camera: none (it was never recorded; take.sh cam2 record start, before you film)"
  elif said="$(timeout -k 5 120 "$HERE/take.sh" cam2 sync "$CLIP" "${made[@]}" 2>&1)"; then
    echo "second camera: found, $(sed -n 's/^Second camera: //p' <<<"$said" | sed -n 1p)"
  else
    echo "second camera: not in this take. $(tail -n 1 <<<"$said")"
  fi
}

ship_body() { # DIR USER@HOST BENCH: a new folder in takes/ there; one of that name stays as it is
  local name="${1##*/}" frames there
  [[ "$name" =~ ^[A-Za-z0-9_][A-Za-z0-9._-]*$ ]] || no "A take's folder is named in letters, digits, . _ and -, not \"$name\"."
  frames="$(sed -n 's/^frames *= *\([0-9]*\).*/\1/p' "$1/take.toml" | sed -n 1p)"
  there="$(find "$1/frames" -maxdepth 1 -name '[0-9]*.jpg' 2>/dev/null | wc -l)"
  [[ -f "$1/clip.gmk" && "${frames:-0}" -gt 0 && "$there" == "$frames" ]] \
    || no "Not shipped: the take in $1 is not whole (take.toml says ${frames:-no} frames, $there are there)."
  # (The bench does not look at a folder whose name begins with a point.)
  # shellcheck disable=SC2029  # (The names are this side's.)
  tar -cf - -C "$1" take.toml clip.gmk frames | ssh -o BatchMode=yes -o ConnectTimeout=8 "$2" "cd $3 2>/dev/null || exit 9
    mkdir -p takes && cd takes || exit 1
    [ ! -e '$name' ] || exit 7
    mkdir '.$name.part.'\$\$ && tar -xf - -C '.$name.part.'\$\$ && mv -nT '.$name.part.'\$\$ '$name'" && {
    echo "Shipped: $(sed -n 's/^name = //p' "$1/take.toml"). It is in his bench under Filmed takes."
    return
  }
  case $? in
    7) no "Not shipped: he has a take of that name already ($2:~/$3/takes/$name). It was left as it is." ;;
    9) no "The pose bench is not at $2:~/$3." ;;
    *) no "Not shipped: $2 did not take it, or does not answer." ;;
  esac
}

ship() {
  local to="pezo@192.168.1.41" over="" dir="" bench="Downloads/gamengine-pose" a
  for a in "$@"; do
    case "$a" in
      --over) over=1 ;;
      -*) no "I do not know $a. take.sh ship DIR [USER@HOST] [--over]" ;;
      *) if [[ -z "$dir" ]]; then dir="$a"; else to="$a"; fi ;;
    esac
  done
  [[ -n "$dir" ]] || no "Which take? take.sh ship DIR [USER@HOST]"
  [[ -f "$dir/take.toml" ]] || no "There is no take in $dir (no take.toml)."
  dir="$(cd "$dir" && pwd)"
  if /usr/bin/grep -q '^format = 2$' "$dir/take.toml"; then ship_body "$dir" "$to" "$bench" && return; fi
  local play="${GM_PLAY:-$REPO/scripts/dev/play.sh}"
  if /usr/bin/grep -qE '^ *pose-take\)' "$play" 2>/dev/null; then
    exec "$play" pose-take "$dir" "$to"
  fi
  ready
  WORK="$(mktemp -d "${TMPDIR:-/tmp}/gm-take.XXXXXX")"
  trap done_with_work EXIT
  TAKE="$dir"
  local far=(ssh -o BatchMode=yes -o ConnectTimeout=8 "$to") shipped
  # (`new`: a bench that was shipped and is started next.)
  shipped="$("${far[@]}" "cd $bench 2>/dev/null || exit 9; for d in new bundle; do [ -x \$d/gm-pose ] && { echo \$d; exit; }; done; exit 9")" \
    || no "The pose bench is not at $to:~/$bench, or the PC does not answer."
  if "${far[@]}" "cd $bench && [ -e .filmed-grips.toml.open ] && ! flock -n -x .filmed-grips.toml.open true"; then
    no "The pose bench is open there on the filmed table: close its window first. Nothing was changed."
  fi
  "${far[@]}" "cd $bench && if [ -f filmed-grips.toml ]; then cat filmed-grips.toml; fi" >"$WORK/there.toml"
  if [[ -s "$WORK/there.toml" && -z "$over" ]] && ! reader sum <"$WORK/there.toml"; then
    no "filmed-grips.toml there is not as this command left it: made by hand, or saved into since. Nothing was changed; --over puts the take over it."
  fi
  local t
  for t in grips anims; do "${far[@]}" "cat $bench/$shipped/assets/content/$t.toml" >"$WORK/$t.toml"; done
  reader tables </dev/null || no "The take's row could not be put into the bench's table."
  # Both are tried beside the old ones and take their place only when the bench reads them.
  for t in grips anims; do "${far[@]}" "cat > $bench/filmed-$t.toml.part" <"$WORK/filmed-$t.toml"; done
  if ! "${far[@]}" "cd $bench/$shipped && ./gm-pose --pose-check --grips ../filmed-grips.toml.part --anims ../filmed-anims.toml.part" >"$WORK/check.log" 2>&1; then
    "${far[@]}" "cd $bench && rm -f filmed-grips.toml.part filmed-anims.toml.part"
    tail -n 3 "$WORK/check.log" >&2
    no "The bench there does not take this row. Nothing was changed."
  fi
  "${far[@]}" "cd $bench && mv filmed-grips.toml.part filmed-grips.toml && mv filmed-anims.toml.part filmed-anims.toml"
  tail -n 1 "$WORK/check.log"
  echo "Shipped: $(sed -n 's/^name = //p' "$dir/take.toml"). He starts it there with:"
  echo "  ~/$bench/pose --grips filmed-grips.toml --anims filmed-anims.toml"
}

TRAY="Downloads/gamengine-capture"

tray_there() { # USER@HOST -> FAR, the way there
  FAR=(ssh -o BatchMode=yes -o ConnectTimeout=8 "$1")
  "${FAR[@]}" true || no "$1 does not answer, or wants a password. Nothing was changed."
}

tray_install() {
  local to="${1:-pezo@192.168.1.41}" me main
  tray_there "$to"
  # (This machine as his PC sees it; the tray calls back over ssh, and only looks whether it can.)
  # shellcheck disable=SC2016
  me="$(id -un)@$("${FAR[@]}" 'echo "${SSH_CONNECTION%% *}"')"
  "${FAR[@]}" "ssh -o BatchMode=yes -o ConnectTimeout=8 $me true" \
    || no "$to cannot reach $me over ssh without a password, and the tray needs that. Nothing was changed."
  # This tree's take.sh, and the main checkout's for the day this tree is gone.
  main="$(git -C "$REPO" worktree list --porcelain | sed -n '1s/^worktree //p')"
  WORK="$(mktemp -d "${TMPDIR:-/tmp}/gm-take.XXXXXX")"
  trap done_with_work EXIT
  printf '{"dev": "%s", "take_sh": ["%s", "%s"], "captures": "%s", "bench": "~/Downloads/gamengine-pose"}\n' \
    "$me" "$HERE/take.sh" "$main/scripts/dev/capture/take.sh" "$HOME_OF" >"$WORK/where.json"
  python3 -B "$HERE/skills.py" "$REPO/assets/content" "$REPO/assets/words/en.toml" >"$WORK/skills.txt" \
    || no "The menu's list could not be made from the game's tables. Nothing was changed."
  mkdir -p "$HOME_OF/clips"
  local by=(rsync -a -e "ssh -o BatchMode=yes -o ConnectTimeout=8")
  "${by[@]}" "$HERE"/tray/{tray.py,taking.py,idle.svg,working.svg,refused.svg} "$WORK"/{where.json,skills.txt} "$to:$TRAY/"
  "${by[@]}" --ignore-existing "$HERE/tray/my-skills.txt" "$to:$TRAY/"
  "${FAR[@]}" "python3 $TRAY/tray.py --install"
}

tray_remove() {
  local to="${1:-pezo@192.168.1.41}"
  tray_there "$to"
  "${FAR[@]}" "[ -f $TRAY/tray.py ]" || no "There is no tray at $to:~/$TRAY."
  "${FAR[@]}" "python3 $TRAY/tray.py --remove"
}

run_tests() {
  ready
  docker run --rm --network none -u "$(id -u):$(id -g)" -v "$HERE:/capture:ro" -v "$GRIPS:/grips.toml:ro" \
    -v "$REPO/assets/content:/content:ro" -v "$REPO/assets/words:/words:ro" -v "$HERE/take.sh:/take.sh:ro" -e PYTHONDONTWRITEBYTECODE=1 -e MPLCONFIGDIR=/tmp -e OPENBLAS_NUM_THREADS=1 \
    -v "$REPO/scripts/art:/art:ro" -w /capture "$IMAGE" python -m unittest discover -s tests
  "$HERE/tests/words.sh"
  # (Outside the image: the second camera's stand-in, with this machine's ffmpeg.)
  IMAGE="$IMAGE" python3 -B "$HERE/tests/live.py"
}

case "${1:-}" in
  import) shift && import "$@" ;;
  keep) shift && keep "$@" ;;
  body) shift && body "$@" ;;
  ship) shift && ship "$@" ;;
  tray-install) shift && tray_install "$@" ;;
  tray-remove) shift && tray_remove "$@" ;;
  test) run_tests ;;
  cam2) shift && cam2 "$@" ;;
  *) sed -n '2,/^set -/{/^#/s/^# \{0,1\}//p}' "$0" && exit 2 ;;
esac
