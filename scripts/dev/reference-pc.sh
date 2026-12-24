#!/usr/bin/env bash
# The reference player machine (docs/BUILDING.md, "The reference machine"): the director's own
# PC, a slow processor with a real discrete GPU (A10-7800, GTX 1060 6 GB). This script, run on
# the build machine, copies a release client and what it draws to a directory of its own on the
# PC (~/gm-reference, nothing else is touched there), waits until the GPU is free, runs the
# standard set of benches there WITHOUT A WINDOW (`gm-client --headless` on the real adapter:
# no display, no settings file, no sound) and brings the numbers back as one table against
# budgets.toml. Nothing is built on the PC.
#
#   scripts/dev/reference-pc.sh run [options]   copy, wait for the GPU, measure, print the table
#   scripts/dev/reference-pc.sh status          the PC's GPU and load, and whether anything of ours runs there
#   scripts/dev/reference-pc.sh table DIR       the table again from a finished run's directory
#
# Options of `run`:
#   --bin DIR        where gm-client (and gm-tools, for the crowd's avatars) are; default target/release
#   --tree DIR       the checkout whose assets that client draws (default: this one)
#   --avatars DIR    the crowd wears the .gmm files of DIR, in turn (default: 100 made by gm-tools model synth)
#   --extra "ARGS"   more arguments for the client in every scene (a variant: "--air plain",
#                    "--texture-tier base"), named in the table
#   --sizes "A B"    sizes to render at; default "1920x1080" and the PC's own screen when it can be read
#   --runs N         timed runs of each scene (default 3; the table has their medians)
#   --wait MINUTES   how long to wait for a free GPU in all (default 60)
#   --only NAME      the scenes of the set so named (as in the table; a shell pattern: "town, * bodies")
#   --out DIR        where the logs and the table are kept (default target/reference-pc/TIME)
#   --gate           exit 1 when a scene misses a budget (default: the table says so and the exit is 0)
# Environment: GM_REFERENCE_PC (default pezo@192.168.1.41), POLL (seconds between looks at a
# busy GPU, default 180), MAX_UTIL (default 40, per cent), MIN_FREE_MIB (default 3072), MAX_LOAD
# (not set: the processor's load is written beside each scene and never waited for; set, e.g.
# 1.5 for a nightly run: a scene also waits until the one-minute load average is under it).
#
# The owner uses that machine. So: before every scene the GPU is looked at (the busiest of five
# readings); above MAX_UTIL per cent busy, or with less than MIN_FREE_MIB of its memory free, he
# is playing or rendering and the run waits, looks again every POLL seconds, and gives up after
# --wait minutes saying what it saw (exit 3). Campaign jobs share the GPU through one lock,
# ~/gm-reference/gpu.lock (`flock`), held for one scene at a time. Everything runs at nice 19,
# never with a DISPLAY, and nothing is left running.
set -uo pipefail
SELF="$(cd "$(dirname "$0")" && pwd)/$(basename "$0")"
ROOT="$(cd "$(dirname "$0")/../.." 2>/dev/null && pwd)"   # (on the PC: unused)
PC="${GM_REFERENCE_PC:-pezo@192.168.1.41}"
POLL="${POLL:-180}"; MAX_UTIL="${MAX_UTIL:-40}"; MIN_FREE_MIB="${MIN_FREE_MIB:-3072}"; MAX_LOAD="${MAX_LOAD:-}"
SSH=(ssh -o BatchMode=yes -o ConnectTimeout=10)

# The standard set: NAME | map | sweep or crowd N | start (empty: the map's own start) | frames.
# A sweep turns the camera 20 degrees a second: 1,080 frames are once round. The arrival is where
# a newcomer first stands, in the Yard. The crowd scenes are the avatars gate's
# (scripts/check-avatars.sh): distinct generated avatars at the triangle ceiling in front of the
# map's start, fetched through a 32 MiB cache.
SCENES=(
  "town, arrival|town|sweep|0,-1632,40,90|1080"
  "town, the Square|town|sweep|0,-420,40,90|1080"
  "dungeon, the Hall|dungeon|sweep|-520,0,-120,0|1080"
  "dungeon, the Warden's Chamber|dungeon|sweep|1152,-380,-344,270|1080"
  "town, 48 bodies|town|crowd 48||1200"
  "town, 100 bodies|town|crowd 100||1200"
)
AVATARS=100

die() { echo "reference-pc: $*" >&2; exit 2; }
budget() { awk -v sec="[$1]" -v key="$2" '/^\[/{s=$1} s==sec && $1==key {print $3; exit}' "$ROOT/budgets.toml"; }

# ---------------------------------------------------------------------------------------------
# On the PC (this same file, copied to ~/gm-reference and run there by `run`).
# ---------------------------------------------------------------------------------------------

# The busiest of five readings a second apart: "UTIL USED_MIB TOTAL_MIB".
gpu_look() {
  local u m t bu=0 bm=0 bt=0 i
  for i in 1 2 3 4 5; do
    IFS=', ' read -r u m t < <(nvidia-smi --query-gpu=utilization.gpu,memory.used,memory.total --format=csv,noheader,nounits)
    [[ "$u" =~ ^[0-9]+$ && "$m" =~ ^[0-9]+$ ]] || { echo "x x x"; return 1; }
    ((u > bu)) && bu=$u; ((m > bm)) && bm=$m; bt=$t
    ((i < 5)) && sleep 1
  done
  echo "$bu $bm $bt"
}

# Programs running from ~/gm-reference: their pids.
ours() {
  local p exe
  for p in /proc/[0-9]*; do
    exe="$(readlink "$p/exe" 2>/dev/null)" || continue
    [[ "$exe" == "$REF/"* ]] && echo "${p#/proc/}"
  done
}

pc_status() {
  REF="$HOME/gm-reference"
  echo "machine: $(uname -n), $(nproc) threads, load $(cut -d' ' -f1-3 /proc/loadavg)"
  nvidia-smi --query-gpu=name,driver_version,utilization.gpu,memory.used,memory.total --format=csv,noheader \
    | sed 's/^/gpu: /'
  if exec 8<"$REF/gpu.lock" && flock -n 8; then echo "gpu lock: free"; flock -u 8; else echo "gpu lock: held by a campaign job"; fi
  echo "screen: $(pc_screen || echo "not known")"
  echo "build: $(cat "$REF/build/LABEL" 2>/dev/null || echo none)"
  local left; left="$(ours | tr '\n' ' ')"
  echo "running from ~/gm-reference: ${left:-nothing}"
}

# The size of the owner's screen, from the X server's own log (a system log anyone may read:
# his display is never asked). Nothing when it cannot be read.
pc_screen() {
  sed -n 's/.*Setting mode "[^@]*@\([0-9]\+x[0-9]\+\) .*/\1/p' /var/log/Xorg.0.log 2>/dev/null | tail -1 | command grep -E '^[0-9]+x[0-9]+$'
}

# However the run ends: no client of ours is left (the one this run started, and any other
# program from ~/gm-reference: this run holds run.lock, so there is no second run's), and the
# cache of the last scene is emptied. A fixed place of ours, emptied and kept.
pid=""
pc_cleanup() {
  local left
  [[ -n "$pid" ]] && kill "$pid" 2>/dev/null
  left="$(ours)"
  if [[ -n "$left" ]]; then
    # shellcheck disable=SC2086
    kill $left 2>/dev/null; sleep 1; kill -9 $left 2>/dev/null
  fi
  [[ -d "$REF/tmp/cache" ]] && find "$REF/tmp/cache" -mindepth 1 -delete 2>/dev/null
  return 0
}

# One run of the client: LOG SAMPLE(0|1) ARGS... Sets `peak_gpu` (MiB of the GPU's memory the
# process held at its most, read five times a second when SAMPLE is 1: what the driver gave it,
# in the blocks it asks for, not what it filled) and returns the client's status.
peak_gpu=0
client() {
  local log="$1" sample="$2" began=$SECONDS said=$SECONDS m rc; shift 2
  peak_gpu=0
  find "$REF/tmp/cache" -mindepth 1 -delete 2>/dev/null
  nice -n 19 ./gm-client "$@" >"$log" 2>&1 7<&- 8<&- &
  pid=$!
  while kill -0 "$pid" 2>/dev/null; do
    if ((sample)); then
      m="$(nvidia-smi --query-compute-apps=pid,used_memory --format=csv,noheader,nounits | awk -F', ' -v p="$pid" '$1==p {print $2}')"
      [[ "$m" =~ ^[0-9]+$ ]] && ((m > peak_gpu)) && peak_gpu=$m
      sleep 0.2
    else
      sleep 0.25
    fi
    # A word a second to whoever started this: when the connection is gone the write fails,
    # and this run ends at once with its client (pc_cleanup).
    if ((SECONDS != said)); then echo REF-ALIVE; said=$SECONDS; fi
    # A client that does not end: asked to, then made to.
    if ((SECONDS - began > 305)); then kill -9 "$pid" 2>/dev/null
    elif ((SECONDS - began > 300)); then kill "$pid" 2>/dev/null; echo "ended after 300 s" >>"$log"; fi
  done
  wait "$pid"; rc=$?; pid=""
  return $rc
}

# The value of KEY=value on the last line of LOG that begins with PREFIX.
val() { command grep -a "^$2" "$1" | tail -1 | sed -n "s/.*[ :]$3=\([0-9.]*\).*/\1/p"; }

# One scene at one size: a first run that is not timed (the files come off the disk, the
# driver's cache fills; the GPU memory is read during it and a picture is kept), then RUNS
# timed runs nobody reads over. Exit: 0 measured, 75 the lock is held, 76 the GPU is in use.
pc_scene() { # index name map kind start frames size picture(0|1)
  local n="$1" name="$2" map="$3" kind="$4" start="$5" frames="$6" size="$7" picture="$8"
  local util used total free load args log r rc adapter shot
  exec 8<"$REF/gpu.lock"
  flock -n 8 || return 75
  sleep 2
  read -r util used total < <(gpu_look)
  [[ "$util" == x ]] && { echo "REF-ERROR nvidia-smi gave no reading"; flock -u 8; return 1; }
  free=$((total - used))
  if ((util > MAX_UTIL || free < MIN_FREE_MIB)); then
    busy="$util % busy, $free MiB free"
    flock -u 8; return 76
  fi
  load="$(cut -d' ' -f1 /proc/loadavg)"
  if [[ -n "$MAX_LOAD" ]] && awk -v l="$load" -v m="$MAX_LOAD" 'BEGIN {exit !(l > m)}'; then
    busy="the processor's load is $load, over $MAX_LOAD"
    flock -u 8; return 76
  fi
  args=(--headless --map "assets/maps/built/$map.bsp" --bench "$frames" --size "$size")
  [[ -n "$start" ]] && args+=(--start "$start")
  args+=("${EXTRA[@]}")
  if [[ "$kind" == crowd* ]]; then
    args+=(--crowd "${kind#crowd }" --crowd-dir "$REF/avatars/$AVATARS" --cache-dir "$REF/tmp/cache" --cache-mb "$CACHE_MB")
  fi
  for r in $(seq 0 "$RUNS"); do
    log="$OUT/scene$n-$size-run$r.log"
    if ((r == 0)); then
      shot=(); ((picture)) && shot=(--screenshot "$OUT/scene$n.ppm")
      client "$log" 1 "${args[@]}" "${shot[@]}"; rc=$?
    else
      client "$log" 0 "${args[@]}"; rc=$?
    fi
    adapter="$(command grep -a '^bench: mode=' "$log" | tail -1 | sed -n 's/.*adapter="\([^"]*\)".*device_type=\([A-Za-z]*\).*/\1 (\2)/p')"
    printf 'REF\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' \
      "$name" "$size" "$r" "$rc" "${adapter:-?}" \
      "$(val "$log" 'bench: frames=' fps_avg)" "$(val "$log" 'bench: frames=' frame_ms_avg)" \
      "$(val "$log" 'bench: frames=' frame_ms_p50)" "$(val "$log" 'bench: frames=' frame_ms_p99)" \
      "$(val "$log" 'bench: frames=' frame_ms_max)" \
      "$(val "$log" 'bench: cpu_ms_avg=' cpu_ms_p50)" "$(val "$log" 'bench: cpu_ms_avg=' cpu_ms_p99)" \
      "$(val "$log" 'bench: cpu_ms_avg=' gpu_wait_ms_p50)" "$(val "$log" 'bench: cpu_ms_avg=' gpu_wait_ms_p99)" \
      "$(val "$log" 'bench: peak_rss_bytes=' peak_rss_bytes)" "$peak_gpu" \
      "$(val "$log" 'avatars: ' models_ready)" "$(val "$log" 'avatars: ' triangles)" \
      "$util% ${used}MiB" "$load" "$(val "$log" 'bench: cpu_ms_avg=' process_cpu_ms_avg)" \
      "$(val "$log" 'scenery: ' instances)" "$(val "$log" 'scenery: ' triangles)"
    ((rc == 0)) || { tail -5 "$log" | sed 's/^/REF-LOG /'; break; }
  done
  flock -u 8
  return 0
}

pc_run() { # stamp runs wait_seconds cache_mb only extra sizes...
  REF="$HOME/gm-reference"
  [[ -n "${HOME:-}" && -x "$REF/build/gm-client" ]] || { echo "REF-ERROR no client in ~/gm-reference/build"; exit 2; }
  local stamp="$1" wait_s="$3" only="$5"; RUNS="$2"; CACHE_MB="$4"
  read -r -a EXTRA <<<"$6"; shift 6
  OUT="$REF/results/$stamp"
  mkdir -p "$OUT" "$REF/tmp/cache" "$REF/xdg/cache" "$REF/xdg/config" "$REF/xdg/data" || exit 2
  # One run on this machine at a time, wherever it was started from.
  exec 7>>"$REF/run.lock"
  flock -n 7 || { echo "REF-ERROR another reference run is on this machine"; exit 2; }
  # Never his session: no display of any kind, and what a driver or a library would write to
  # his home (a shader cache) goes to ours.
  unset DISPLAY WAYLAND_DISPLAY XAUTHORITY
  export XDG_CACHE_HOME="$REF/xdg/cache" XDG_CONFIG_HOME="$REF/xdg/config" XDG_DATA_HOME="$REF/xdg/data"
  export TMPDIR="$REF/tmp"
  export __GL_SHADER_DISK_CACHE_PATH="$REF/xdg/cache"
  cd "$REF/build" || exit 2
  trap pc_cleanup EXIT
  trap 'exit 130' INT TERM HUP PIPE
  local sizes=("$@") waited=0 deadline=$((SECONDS + wait_s)) n=0 i s size name map kind start frames rc nap why
  echo "REF-MACHINE $(uname -n): $(sed -n 's/^model name[^:]*: //p' /proc/cpuinfo | head -1), $(nproc) threads; $(nvidia-smi --query-gpu=name,driver_version --format=csv,noheader); screen $(pc_screen || echo "not known"); build $(cat LABEL 2>/dev/null)${EXTRA[*]:+; every scene with ${EXTRA[*]}}"
  for s in "${SCENES[@]}"; do
    n=$((n + 1))
    IFS='|' read -r name map kind start frames <<<"$s"
    # shellcheck disable=SC2053
    [[ -z "$only" || "$name" == $only ]] || continue
    for size in "${sizes[@]}"; do
      while :; do
        busy=""
        pc_scene "$n" "$name" "$map" "$kind" "$start" "$frames" "$size" "$([[ "$size" == "${sizes[0]}" ]] && echo 1 || echo 0)"; rc=$?
        case $rc in
          0) break ;;
          75) why="another campaign job holds the GPU lock"; nap=20 ;;
          76) why="the machine is in use ($busy)"; nap=$POLL ;;
          *) exit 2 ;;
        esac
        if ((SECONDS + nap > deadline)); then
          echo "REF-GAVE-UP at \"$name\" $size after waiting $waited s: $why"
          echo "REF-WAITED $waited"
          exit 3
        fi
        echo "REF-WAIT $(date +%T) \"$name\" $size: $why; looking again in $nap s"
        for ((i = 0; i < nap; i += 5)); do sleep 5; echo REF-ALIVE; done
        waited=$((waited + nap))
      done
    done
  done
  echo "REF-WAITED $waited"
  pc_cleanup
  local left; left="$(ours | tr '\n' ' ')"
  echo "REF-LEFT ${left:-nothing}"
}

# ---------------------------------------------------------------------------------------------
# On the build machine.
# ---------------------------------------------------------------------------------------------

# The table of a run's directory (results.tsv, as the PC printed it), against the budgets.
table() {
  local dir="$1"
  [[ -s "$dir/results.tsv" ]] || die "no results.tsv in $dir"
  MIN_FPS="$(budget client min_fps)" MAX_P99="$(budget avatars max_frame_ms_p99)" \
  MAX_RSS="$(budget client max_rss_bytes)" python3 - "$dir" <<'PY'
import os, statistics, sys
d = sys.argv[1]
min_fps, max_p99, max_rss = (float(os.environ[k]) for k in ("MIN_FPS", "MAX_P99", "MAX_RSS"))
rows, order, machine, notes = {}, [], "", []
for line in open(os.path.join(d, "results.tsv"), encoding="utf-8", errors="replace"):
    line = line.rstrip("\n")
    if line.startswith("REF-MACHINE "):
        machine = line[len("REF-MACHINE "):]
    elif line.startswith(("REF-GAVE-UP", "REF-WAITED", "REF-LEFT", "REF-ERROR", "REF-LOG")):
        notes.append(line)
    elif line.startswith("REF\t"):
        f = line.split("\t")[1:]
        key = (f[0], f[1])
        if key not in rows:
            rows[key] = []
            order.append(key)
        rows[key].append(f)
num = lambda s: float(s) if s not in ("", "?") else None
def med(runs, i):
    v = [num(r[i]) for r in runs if len(r) > i and num(r[i]) is not None]
    return statistics.median(v) if v else None
def cell(v, fmt="{:.2f}"):
    return "-" if v is None else fmt.format(v)
if not order:
    print("No scene was measured.")
    for n in notes:
        print(n)
    sys.exit(1)
print(f"Machine: {machine}")
print(f"Budgets: at least {min_fps:.0f} fps on average ([client] and [avatars] min_fps), the 99th percentile frame "
      f"within {max_p99:.0f} ms ([avatars] max_frame_ms_p99), peak RSS within {max_rss / 1048576:.0f} MiB ([client] max_rss_bytes).")
print()
print("| Scene | Size | fps | Frame ms: mean | median | p99 (runs) | max | To submit | GPU wait | CPU time | Peak RSS MB | GPU MiB | GPU before, load | Budgets |")
print("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
missed = 0
for key in order:
    runs = rows[key]
    cold = [r for r in runs if r[2] == "0"]
    timed = [r for r in runs if r[2] != "0" and r[3] == "0"]
    failed = [r for r in runs if r[3] != "0"]
    if failed or not timed:
        print(f"| {key[0]} | {key[1]} | not measured: the client ended with status {failed[0][3] if failed else '?'} ||||||||||||")
        missed += 1
        continue
    fps, avg, p50, p99, mx = (med(timed, i) for i in (5, 6, 7, 8, 9))
    if None in (fps, avg, p50, p99, mx):
        print(f"| {key[0]} | {key[1]} | not measured: the client printed no frame times ||||||||||||")
        missed += 1
        continue
    p99s = [num(r[8]) for r in timed if num(r[8]) is not None]
    cpu, wait, own = med(timed, 10), med(timed, 12), med(timed, 20)
    rss = max(num(r[14]) or 0 for r in timed)
    gpu = num(cold[0][15]) if cold else None
    last = timed[-1]
    drawn = []
    if last[16]: drawn.append(f"{last[16]} models, {int(last[17] or 0):,} triangles")
    if len(last) > 22 and last[21]: drawn.append(f"scenery in the last frame: {last[21]} props drawn, {int(last[22] or 0):,} triangles")
    bodies = f" ({'; '.join(drawn)})" if drawn else ""
    adapters = {r[4] for r in runs}
    bad = []
    if fps < min_fps: bad.append(f"{fps:.0f} fps under {min_fps:.0f}")
    if p99 > max_p99: bad.append(f"p99 over {max_p99:.0f} ms")
    if rss > max_rss: bad.append(f"RSS over {max_rss / 1048576:.0f} MiB")
    if any("DiscreteGpu" not in a for a in adapters): bad.append("not the discrete GPU: " + ", ".join(sorted(adapters)))
    missed += bool(bad)
    print(f"| {key[0]}{bodies} | {key[1]} | {fps:.0f} | {avg:.2f} | {p50:.2f} | {p99:.2f} ({min(p99s):.2f} to {max(p99s):.2f}) | {mx:.2f} "
          f"| {cell(cpu)} | {cell(wait)} | {cell(own)} | {rss / 1e6:.1f} | {cell(gpu, '{:.0f}')} | {timed[0][18]}, {timed[0][19]} | {'; '.join(bad) if bad else 'within'} |")
print()
adapters = sorted({r[4] for runs in rows.values() for r in runs})
print("Adapter: " + "; ".join(adapters) + f". Each figure is the median of {max((len([r for r in v if r[2] != '0']) for v in rows.values()), default=0)} timed runs"
      " (p99 with the runs' lowest and highest), in milliseconds; RSS is the highest of them. \"To submit\" and"
      " \"GPU wait\" are a median frame's two parts by the clock (the processor's work until the frame is handed"
      " over, then the wait until the GPU has finished it); \"CPU time\" is the processor time the process was"
      " given a frame, all its threads, whoever else wanted the processor. GPU MiB is what the driver gave the"
      " process (in the blocks it asks for), read during a first run that is not timed (it also writes the"
      " picture). \"GPU before, load\" is"
      " what the owner's own programs held when the scene began: with the load near the machine's threads the"
      " processor was shared, and p99 and max are upper bounds (the benches run at nice 19).")
for n in notes:
    print(n)
sys.exit(1 if missed else 0)
PY
}

# This file on the PC, where its other half runs.
send_self() {
  "${SSH[@]}" "$PC" 'mkdir -p ~/gm-reference/build ~/gm-reference/avatars && : >>~/gm-reference/gpu.lock' || die "cannot reach $PC"
  rsync -a "$SELF" "$PC:gm-reference/reference-pc.sh" || die "rsync of this script failed"
}

status() { send_self; "${SSH[@]}" "$PC" 'bash ~/gm-reference/reference-pc.sh pc-status'; }

run() {
  local bin="$ROOT/target/release" tree="$ROOT" avatars="" extra="" sizes="" runs=3 wait_min=60 only="" out="" gate=0
  while (($#)); do
    case "$1" in
      --bin) bin="$(cd "$2" && pwd)" || die "--bin $2"; shift ;;
      --tree) tree="$(cd "$2" && pwd)" || die "--tree $2"; shift ;;
      --avatars) avatars="$(cd "$2" && pwd)" || die "--avatars $2"; shift ;;
      --extra) extra="$2"; shift ;;
      --sizes) sizes="$2"; shift ;;
      --runs) runs="$2"; shift ;;
      --wait) wait_min="$2"; shift ;;
      --only) only="$2"; shift ;;
      --out) out="$2"; shift ;;
      --gate) gate=1 ;;
      *) die "unknown option $1 (see the head of $0)" ;;
    esac
    shift
  done
  [[ "$runs" =~ ^[0-9]+$ && "$wait_min" =~ ^[0-9]+$ ]] && ((runs >= 1)) || die "--runs and --wait are numbers"
  local cache_mb; cache_mb="$(budget avatars cache_cap_mb)"
  [[ "$cache_mb" =~ ^[0-9]+$ ]] || die "budgets.toml has no [avatars] cache_cap_mb"
  [[ -x "$bin/gm-client" ]] || die "no gm-client in $bin (build: cargo build --release -p gm-client -p gm-tools --locked, or --bin DIR)"
  # One run from this machine at a time: two would empty each other's cache directory.
  exec 9>"${TMPDIR:-/tmp}/gm-reference-pc.lock"
  flock -n 9 || die "another reference-pc.sh runs on this machine"
  [[ -d "$tree/assets/maps/built" ]] || die "no assets/maps/built in $tree"
  cd "$tree" || exit 2
  local stamp; stamp="$(date +%Y%m%d-%H%M%S)"
  out="${out:-$ROOT/target/reference-pc/$stamp}"; mkdir -p "$out" || exit 2

  # The crowd's avatars, as scripts/check-avatars.sh makes and keeps them.
  if [[ -z "$avatars" ]]; then
    avatars="$ROOT/target/avatars/$AVATARS"
    if [[ ! -f "$avatars/.stamp" ]]; then
      [[ -x "$bin/gm-tools" ]] || die "no gm-tools in $bin to make the crowd's avatars"
      echo "making $AVATARS avatars at the triangle ceiling (minutes on a busy machine) ..."
      mkdir -p "$avatars"
      "$bin/gm-tools" model synth --count "$AVATARS" --out "$avatars" --ingest >"$out/synth.log" 2>&1 || { tail -5 "$out/synth.log"; die "gm-tools model synth failed"; }
      touch "$avatars/.stamp"
    fi
  fi
  (($(find "$avatars" -maxdepth 1 -name '*.gmm' | wc -l) >= 1)) || die "no .gmm file in $avatars"

  echo "copying the client, its assets and the crowd's avatars to $PC:gm-reference ..."
  send_self
  # Fixed places of ours on the PC; --delete only inside them.
  rsync -a --delete -R assets/built assets/maps/built assets/textures "$PC:gm-reference/build/" || die "rsync of the assets failed"
  rsync -a "$bin/gm-client" "$PC:gm-reference/build/gm-client" || die "rsync of the client failed"
  rsync -a --delete --include='*.gmm' --exclude='*' "$avatars/" "$PC:gm-reference/avatars/$AVATARS/" || die "rsync of the avatars failed"
  local label; label="$(git -C "$tree" describe --always --dirty 2>/dev/null) client $(sha256sum "$bin/gm-client" | cut -c1-12) $(stat -c %s "$bin/gm-client") bytes"
  "${SSH[@]}" "$PC" "cat > ~/gm-reference/build/LABEL" <<<"$label"

  if [[ -z "$sizes" ]]; then
    sizes="1920x1080"
    local screen; screen="$("${SSH[@]}" "$PC" 'bash ~/gm-reference/reference-pc.sh pc-screen')"
    [[ "$screen" =~ ^[0-9]+x[0-9]+$ && "$screen" != 1920x1080 ]] && sizes+=" $screen"
  fi
  echo "measuring on $PC at $sizes ($runs timed runs a scene; waiting up to $wait_min min for a free GPU) ..."
  # shellcheck disable=SC2086,SC2029
  "${SSH[@]}" "$PC" "POLL=$POLL MAX_UTIL=$MAX_UTIL MIN_FREE_MIB=$MIN_FREE_MIB MAX_LOAD=$MAX_LOAD bash ~/gm-reference/reference-pc.sh on-pc $stamp $runs $((wait_min * 60)) $cache_mb $(printf '%q' "$only") $(printf '%q' "$extra") $sizes" \
    | awk '!/^REF-ALIVE/ {print; fflush()}' | tee "$out/results.tsv" | awk '!/^REF\t/ {print; fflush()}'
  local rc=${PIPESTATUS[0]}
  rsync -a --exclude='*.ppm' "$PC:gm-reference/results/$stamp/" "$out/logs/" 2>/dev/null
  rsync -a --include='*.ppm' --exclude='*' "$PC:gm-reference/results/$stamp/" "$out/pictures/" 2>/dev/null
  "${SSH[@]}" "$PC" "find ~/gm-reference/results -name '*.ppm' -delete" 2>/dev/null
  # The pictures as PNG where Pillow is installed (a look at what was measured).
  python3 - "$out/pictures" 2>/dev/null <<'PY'
import glob, os, sys
from PIL import Image
for p in glob.glob(os.path.join(sys.argv[1], "*.ppm")):
    Image.open(p).save(p[:-4] + ".png")
    os.remove(p)
PY
  echo
  table "$out" | tee "$out/table.md"
  local missed=${PIPESTATUS[0]}
  echo; echo "kept in $out (results.tsv, table.md, logs/, pictures/ of each scene's last frame)"
  ((rc == 3)) && { echo "NOT MEASURED in full: the machine was never free (see REF-GAVE-UP above)"; exit 3; }
  ((rc != 0)) && { echo "the run on the PC failed with status $rc"; exit 2; }
  ((gate && missed)) && exit 1
  exit 0
}

case "${1:-}" in
  run) shift; run "$@" ;;
  status) status ;;
  table) table "${2:?the directory of a finished run}" ;;
  on-pc) shift; pc_run "$@" ;;
  pc-status) pc_status ;;
  pc-screen) pc_screen ;;
  *) sed -n '2,36p' "$SELF" | sed 's/^# \{0,1\}//'; exit 2 ;;
esac
