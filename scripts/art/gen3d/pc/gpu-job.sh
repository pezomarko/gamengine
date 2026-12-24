#!/usr/bin/env bash
# gpu-job.sh COMMAND...: one job on the owner's GPU, politely. Waits until the card is under
# 40 % busy with at least 4 GB free (above that he is playing or rendering), takes the
# campaign's GPU lock (progress/PC.md: flock on ~/gm-reference/gpu.lock), and runs the command
# at the lowest priority. Gives up after an hour of waiting.
set -euo pipefail
LOCK="${GM_GPU_LOCK:-$HOME/gm-reference/gpu.lock}"
[[ -e "$LOCK" ]] || { mkdir -p "$(dirname "$LOCK")"; : > "$LOCK"; }
for _ in $(seq 120); do
  read -r busy free < <(nvidia-smi --query-gpu=utilization.gpu,memory.free --format=csv,noheader,nounits | tr -d ',')
  if (( busy <= 40 && free >= 4000 )); then
    echo "gpu-job: GPU ${busy} % busy, ${free} MiB free: going" >&2
    exec flock -w 3600 "$LOCK" nice -n 19 ionice -c 3 "$@"
  fi
  echo "gpu-job: GPU ${busy} % busy, ${free} MiB free: the owner is using it, waiting 30 s" >&2
  sleep 30
done
echo "gpu-job: the GPU was not free for an hour" >&2
exit 75
