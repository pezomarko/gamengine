#!/usr/bin/env bash
# Fetches what stage 2's programs wrote on the console (ps4/gpu/README.md), through GoldHEN's FTP
# server, into OUT_DIR: stage 0's ps4/logs.sh's way, for stage 2's folders only (the other programs'
# files under /data/gm-port are not ours to collect):
#   gm-port-gpu/   /data/gm-port/gpu: probe.txt, selftest.txt, triangle.ppm, client/out.txt and its
#                  frame, ... (programs and the assets uploaded there only listed, in .listing)
#   loader.log     the loader's log (ps4/loader), appended across runs
#   ps4-kit/       /data/ps4-kit: boot-trace.log (and the run before's), crash.log, hang.log
#   gpu/           /data/Crema/gpu: the kit's RADV log, gpu-fault.txt, gpu-hang.txt, flight/
#   system.txt     listings of /data/sce_coredumps and /data/sce_logs
#   crash-symbolized.txt  when crash.log came: the kit's scripts/crashlog.sh in the stage 2 image,
#                  against ELF (default: the ELF of the program boot-trace.log names last)
# No kernel log: its server takes one reader, and stage 1's recorder holds it.
#   ps4/gpu/fetch.sh ADDRESS OUT_DIR [ELF]
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
ADDRESS="${1:?console address}"
OUT="${2:?output folder}"
ELF="${3:-}"
URL="ftp://$ADDRESS:${PS4_FTP_PORT:-2121}"
ftp() { curl -sS --disable-epsv --connect-timeout 10 --max-time 120 "$@"; }
mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)"

listing() { ftp "$URL$1/" 2>/dev/null | tr -d '\r' || true; }
name_of() { awk '{ for (i = 9; i <= NF; i++) printf "%s%s", $i, (i < NF ? " " : "") }' <<<"$1"; }

# fetch_dir REMOTE LOCAL DEPTH [SKIP]: as ps4/logs.sh's
fetch_dir() {
  local remote="$1" dir="$2" depth="$3" skip="${4:-}" list line name n=0
  list="$(listing "$remote")"
  if [[ -z "$list" ]]; then
    echo "  $remote: not there or empty"
    return 0
  fi
  mkdir -p "$dir"
  printf '%s\n' "$list" >"$dir/.listing"
  while IFS= read -r line; do
    name="$(name_of "$line")"
    [[ -z "$name" || "$name" == . || "$name" == .. ]] && continue
    if [[ "${line:0:1}" == d ]]; then
      ((depth > 0)) && fetch_dir "$remote/$name" "$dir/$name" $((depth - 1)) "$skip"
    elif [[ -n "$skip" && "$name" =~ $skip ]]; then
      continue
    elif ftp -o "$dir/$name" "$URL$remote/$name"; then
      n=$((n + 1))
    else
      echo "  $remote/$name: not fetched"
    fi
  done <<<"$list"
  echo "  $remote: $n file(s)"
}

echo "fetch.sh: files of $ADDRESS into $OUT"
# programs and the uploaded assets: listed only
fetch_dir /data/gm-port/gpu "$OUT/gm-port-gpu" 2 '\.(bin|self|elf|pkg|prx|sprx|bsp|lit|lmp|gmm|gmk|gmc|gma|gmw)$'
ftp -o "$OUT/loader.log" "$URL/data/gm-port/loader/loader.log" 2>/dev/null || echo "  loader.log: not fetched"
fetch_dir /data/ps4-kit "$OUT/ps4-kit" 1
fetch_dir /data/Crema/gpu "$OUT/gpu" 1
{
  for d in /data/sce_coredumps /data/sce_logs; do
    echo "== $d"
    list="$(listing "$d")"
    printf '%s\n' "$list"
    while IFS= read -r line; do
      [[ "${line:0:1}" == d ]] || continue
      name="$(name_of "$line")"
      [[ "$name" == . || "$name" == .. ]] && continue
      echo "== $d/$name"
      listing "$d/$name"
    done <<<"$list"
  done
} >"$OUT/system.txt"

if [[ -s "$OUT/ps4-kit/crash.log" ]]; then
  if [[ -z "$ELF" ]]; then
    work="${PS4_GPU_WORK:-$HOME/ps4dev/gm-port/gpu/work}"
    if grep -q "gm-gpu-probe: Rust returned" "$OUT/ps4-kit/boot-trace.log" 2>/dev/null \
      || ! grep -q "gm-gpu-probe" "$OUT/ps4-kit/boot-trace.log" 2>/dev/null; then
      ELF="$work/out/gm-client/gm_client.elf"
    else
      ELF="$work/out/probe/gm_gpu_probe.elf"
    fi
  fi
  # (in a copy: the script may write beside the files it reads)
  "$here/run.sh" -r "$OUT:/fetched" -r "$ELF:/elf/program.elf" bash -c \
    'rm -rf /work/crash-tmp && cp -r /fetched/ps4-kit /work/crash-tmp &&
     bash /home/ps4/ps4-kit/scripts/crashlog.sh -n -o /work/crash-tmp -e /elf/program.elf' \
    >"$OUT/crash-symbolized.txt" 2>&1 || true
  echo "  crash.log symbolized against $ELF: crash-symbolized.txt"
fi
echo "fetch.sh: $OUT"
