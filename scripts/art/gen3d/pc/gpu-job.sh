#!/usr/bin/env bash
# gpu-job.sh COMMAND...: one job on the owner's GPU, politely. Waits until the card is under
# 40 % busy with at least 4 GB free (above that he is playing or rendering), takes the
# campaign's GPU lock (progress/PC.md: flock on ~/gm-reference/gpu.lock), and runs the command
# at the lowest priority.
#
# While the command runs it watches what is not the command's: when another program puts the
# card to work (a quarter of it or more, three looks running, five seconds apart) or takes
# more than a gigabyte of it that was free before, the owner is back: the command is stopped
# and the exit code is 75. Whoever queued it asks again later; a job here writes each result
# as it is done and skips what is there, so what is lost is the piece in hand.
#
#   GM_GPU_WAIT=N   minutes to wait for the card before giving up with 75 (default 60)
set -euo pipefail
LOCK="${GM_GPU_LOCK:-$HOME/gm-reference/gpu.lock}"
[[ -e "$LOCK" ]] || { mkdir -p "$(dirname "$LOCK")"; : > "$LOCK"; }

others() {  # the busiest share of the card (%) and the memory (MiB) of processes that are not ours
  local mine=" $(pgrep -g "$1" 2>/dev/null | tr '\n' ' ') "
  # Columns: gpu pid type sm mem enc dec jpg ofa fb ccpm command.
  nvidia-smi pmon -c 1 -s um 2>/dev/null | awk -v mine="$mine" '
    /^#/ || index(mine, " " $2 " ") { next }
    { if ($4 + 0 > busy) busy = $4 + 0; held += $10 }
    END { print busy + 0, held + 0 }'
}

ready=
for _ in $(seq $(( ${GM_GPU_WAIT:-60} * 2 ))); do
  read -r busy free < <(nvidia-smi --query-gpu=utilization.gpu,memory.free --format=csv,noheader,nounits | tr -d ',')
  if (( busy <= 40 && free >= 4000 )); then ready=1; break; fi
  echo "gpu-job: GPU ${busy} % busy, ${free} MiB free: the owner is using it, waiting 30 s" >&2
  sleep 30
done
[[ -n "$ready" ]] || { echo "gpu-job: the GPU was not free for ${GM_GPU_WAIT:-60} minutes" >&2; exit 75; }

exec 9< "$LOCK"
flock -w 3600 9 || { echo "gpu-job: another job held the lock for an hour" >&2; exit 75; }
read -r _ held0 < <(others 0)
echo "gpu-job: GPU ${busy} % busy, ${free} MiB free: going" >&2
setsid nice -n 19 ionice -c 3 "$@" 9<&- &
job=$!
trap 'kill -TERM -- -$job 2>/dev/null; sleep 2; kill -KILL -- -$job 2>/dev/null; exit 143' TERM INT HUP
strikes=0
while kill -0 "$job" 2>/dev/null; do
  sleep 5
  read -r busy held < <(others "$job")
  if (( busy >= 25 || held > held0 + 1000 )); then strikes=$((strikes + 1)); else strikes=0; fi
  if (( strikes >= 3 )); then
    echo "gpu-job: the owner is using the card (${busy} % busy, ${held} MiB held by others): stopped" >&2
    kill -TERM -- -"$job" 2>/dev/null; sleep 3; kill -KILL -- -"$job" 2>/dev/null || true
    wait "$job" 2>/dev/null || true
    exit 75
  fi
done
code=0; wait "$job" || code=$?
exit "$code"
