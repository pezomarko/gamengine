#!/usr/bin/env bash
# Fetches what the client's runs wrote on the console (docs/PS4.md 9), through GoldHEN's FTP
# server, into OUT_DIR (stage 2's ps4/gpu/fetch.sh's way, for the client's folders only):
#   client/      /data/gm-port/client: runs/ (each run's output), shots/, kit/ (the kit's boot
#                trace, crash.log, hang dumps, profiles/), out.txt, runs-next.txt; the programs
#                and the game's assets only listed (.listing)
#   gamengine/   /data/gamengine: settings.toml, client.log; models/ and shaders/ listed
#   ps4-kit/     /data/ps4-kit: boot-trace*.log, crash.log (where a build before the shim's
#                diagnostics folder wrote them)
#   gpu/         /data/Crema/gpu: the kit's RADV log, gpu-fault.txt, gpu-hang.txt
#   loader.log   the loader's log (appended across runs)
#   system.txt   listings of /data/sce_coredumps and /data/sce_logs
# A crash.log is symbolized with the kit's scripts/crashlog.sh in stage 2's image against ELF
# (default: the no-LTO client's), into crash-symbolized.txt. No kernel log: stage 1's recorder
# holds its one reader.
#   ps4/client/fetch.sh ADDRESS OUT_DIR [ELF]
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
ADDRESS="${1:?console address}"
OUT="${2:?output folder}"
ELF="${3:-}"
URL="ftp://$ADDRESS:${PS4_FTP_PORT:-2121}"
ftp() { curl -sS --disable-epsv --connect-timeout 10 --max-time 300 "$@"; }
mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)"

listing() { ftp "$URL$1/" 2>/dev/null | tr -d '\r' || true; }
name_of() { awk '{ for (i = 9; i <= NF; i++) printf "%s%s", $i, (i < NF ? " " : "") }' <<<"$1"; }

# fetch_dir REMOTE LOCAL DEPTH [SKIP-REGEX] [NO-DESCENT-REGEX]
fetch_dir() {
  local remote="$1" dir="$2" depth="$3" skip="${4:-}" keep_out="${5:-}" list line name n=0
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
      [[ -n "$keep_out" && "$name" =~ $keep_out ]] && { listing "$remote/$name" >"$dir/$name.listing"; continue; }
      ((depth > 0)) && fetch_dir "$remote/$name" "$dir/$name" $((depth - 1)) "$skip" "$keep_out"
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

echo "fetch.sh: the client's files on $ADDRESS into $OUT"
fetch_dir /data/gm-port/client "$OUT/client" 3 '\.(bin|self|elf|pkg|prx|sprx)$' '^(assets|lto|probe)$'
fetch_dir /data/gamengine "$OUT/gamengine" 1 '' '^(models|shaders)$'
fetch_dir /data/ps4-kit "$OUT/ps4-kit" 0
fetch_dir /data/Crema/gpu "$OUT/gpu" 1
ftp -o "$OUT/loader.log" "$URL/data/gm-port/loader/loader.log" 2>/dev/null || echo "  loader.log: not fetched"
{
  for d in /data/sce_coredumps /data/sce_logs; do
    echo "== $d"
    listing "$d"
  done
} >"$OUT/system.txt"

crash=""
for c in "$OUT/client/kit/crash.log" "$OUT/ps4-kit/crash.log"; do
  [[ -s "$c" ]] && crash="$c"
done
if [[ -n "$crash" ]]; then
  ELF="${ELF:-${PS4_CLIENT_WORK:-$HOME/ps4dev/gm-port/client/work}/out/gm-client/gm_client.elf}"
  # (in a copy: the script may write beside the files it reads)
  PS4_GPU_WORK="${PS4_CLIENT_WORK:-$HOME/ps4dev/gm-port/client/work}" \
    "$here/../gpu/run.sh" -r "$(dirname "$crash"):/fetched" -r "$ELF:/elf/program.elf" bash -c \
    'rm -rf /work/crash-tmp && cp -r /fetched /work/crash-tmp &&
     bash /home/ps4/ps4-kit/scripts/crashlog.sh -n -o /work/crash-tmp -e /elf/program.elf' \
    >"$OUT/crash-symbolized.txt" 2>&1 || true
  echo "  $crash symbolized against $ELF: crash-symbolized.txt"
fi
echo "fetch.sh: $OUT"
