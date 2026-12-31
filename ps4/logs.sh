#!/usr/bin/env bash
# Fetches what the console wrote about a run into a dated folder (docs/PS4.md 6), through
# GoldHEN's FTP server, and with --klog first records GoldHEN's kernel log server for a while.
#   ps4/logs.sh ADDRESS [--klog SECONDS] [--out DIR] [--elf ELF]
#   ps4/logs.sh ADDRESS --prepare    makes the folders the programs write into but do not make
#                                    themselves: /data/Crema (the kit's RADV makes only
#                                    /data/Crema/gpu, with a mkdir that fails without its parent:
#                                    then the driver's log goes to the kernel log alone) and
#                                    /data/gm-port. Once per console; harmless again.
# Into $PS4_KIT_DIR/console-logs/YYYY-MM-DD_HHMMSS (or DIR):
#   ps4-kit/       /data/ps4-kit: kit-test.log (the self-test's results), boot-trace.log and the
#                  previous run's, crash.log, hang.log (the kit's runtime/ps4_crashlog.cpp)
#   gpu/           /data/Crema/gpu: the kit's RADV log (radv-ps4.log), gpu-fault.txt, gpu-hang.txt,
#                  flight/ (its Mesa patches write there whatever the app)
#   gm-port/       /data/gm-port: our programs' files and the loader's log (ps4/loader); the
#                  programs themselves (*.bin, *.elf, ...) only in each folder's .listing
#   system.txt     listings of /data/sce_coredumps and /data/sce_logs (the system's own crash
#                  reports; a core dump is encrypted and large: listed, not fetched)
#   klog-raw.txt   with --klog: everything the server on port 3232 sent for SECONDS (the whole
#                  system's lines). Start the recording, then start the program on the console.
#   klog.txt       the lines of it that are ours, the driver's, an app's start and end, a crash
#   crash-symbolized.txt  when crash.log came: the kit's scripts/crashlog.sh run in the image on
#                  the fetched files, symbolized against ELF (default the newest
#                  $PS4_KIT_DIR/pkg/kit-test-v*.elf)
# Environment: PS4_FTP_PORT (2121), PS4_KLOG_PORT (3232).
set -euo pipefail
# shellcheck source=ps4/env.sh
. "$(dirname "$0")/env.sh"
ADDRESS="${1:?console address}"
shift
KLOG=0
OUT=""
ELF=""
PREPARE=0
while (($#)); do
  case "$1" in
    --prepare) PREPARE=1; shift ;;
    --klog) KLOG="$2"; shift 2 ;;
    --out) OUT="$2"; shift 2 ;;
    --elf) ELF="$2"; shift 2 ;;
    *) echo "logs.sh: unknown argument $1" >&2; exit 2 ;;
  esac
done
URL="ftp://$ADDRESS:$PS4_FTP_PORT"
ftp() { curl -sS --disable-epsv --connect-timeout 10 --max-time 120 "$@"; }
if ((PREPARE)); then
  for d in /data/Crema /data/Crema/gpu /data/gm-port /data/gm-port/loader; do
    ftp -o /dev/null -Q "MKD $d" "$URL/" 2>/dev/null || true
    if ftp "$URL$d/" >/dev/null 2>&1; then echo "logs.sh: $d is there"; else echo "logs.sh: $d could not be made" >&2; fi
  done
  exit 0
fi
OUT="${OUT:-$PS4_KIT_DIR/console-logs/$(date '+%Y-%m-%d_%H%M%S')}"
mkdir -p "$OUT"

# A folder's LIST lines; empty when it is not there.
listing() { ftp "$URL$1/" 2>/dev/null | tr -d '\r' || true; }
name_of() { awk '{ for (i = 9; i <= NF; i++) printf "%s%s", $i, (i < NF ? " " : "") }' <<<"$1"; }

# fetch_dir REMOTE LOCAL DEPTH [SKIP]: its files, and its folders' DEPTH levels down; files whose
# names match the regex SKIP are only listed (in LOCAL/.listing, as every folder's LIST is)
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

if ((KLOG > 0)); then
  port="${PS4_KLOG_PORT:-3232}"
  echo "logs.sh: recording the kernel log of $ADDRESS:$port for $KLOG s: start the program now"
  rc=0
  # shellcheck disable=SC2016  # the inner shell expands them
  timeout "$KLOG" bash -c 'exec 3<>"/dev/tcp/$1/$2" || exit 3; cat <&3' _ "$ADDRESS" "$port" \
    >"$OUT/klog-raw.txt" || rc=$?
  ((rc == 0 || rc == 124)) || echo "logs.sh: the kernel log server did not answer (exit $rc)"
  # ours ([kit-test], [gm-...]), the driver's, a title's start and end, a crash or a fault
  grep -a -E '\[kit-test\]|\[gm-|\[guard\]|PKIT0000|GMPT0000|radv|RADV|ac_ps4|Vulkan|[Cc]rash|[Ss]ignal|SIG(SEGV|BUS|ILL|ABRT)|[Ee]xception|[Cc]oredump|[Ff]ault|LoadExec|AppMgr|SceLncService|eboot' \
    "$OUT/klog-raw.txt" >"$OUT/klog.txt" || true
  echo "logs.sh: kernel log $(stat -c %s "$OUT/klog-raw.txt") bytes, $(wc -l <"$OUT/klog.txt") of our lines"
fi

echo "logs.sh: files of $ADDRESS into $OUT"
fetch_dir /data/ps4-kit "$OUT/ps4-kit" 1
fetch_dir /data/Crema/gpu "$OUT/gpu" 1
fetch_dir /data/gm-port "$OUT/gm-port" 2 '\.(bin|self|elf|pkg|prx|sprx)$' # programs: listed only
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
echo "  system crash folders listed in system.txt ($(wc -l <"$OUT/system.txt") lines)"

if [[ -s "$OUT/ps4-kit/crash.log" ]]; then
  if [[ -z "$ELF" ]]; then
    ELF="$(find "$PS4_KIT_DIR/pkg" -name 'kit-test-v*.elf' -printf '%T@ %p\n' 2>/dev/null | sort -n | sed -n '$s/^[^ ]* //p')"
  fi
  case "$OUT/" in
    "$PS4_KIT_DIR"/*) inside="/kit/${OUT#"$PS4_KIT_DIR"/}" ;;
    *) inside="" ;;
  esac
  if [[ -n "$ELF" && -n "$inside" && "$ELF" == "$PS4_KIT_DIR"/* ]]; then
    "$(dirname "$0")/run.sh" bash /home/ps4/ps4-kit/scripts/crashlog.sh -n -o "$inside/ps4-kit" \
      -e "/kit/${ELF#"$PS4_KIT_DIR"/}" >"$OUT/crash-symbolized.txt" 2>&1 || true
    echo "  crash.log symbolized against $ELF: crash-symbolized.txt"
  else
    echo "  crash.log came; not symbolized (the ELF and the folder must be under $PS4_KIT_DIR)"
  fi
fi
[[ -f "$OUT/ps4-kit/kit-test.log" ]] && { echo "== the self-test's last lines"; tail -5 "$OUT/ps4-kit/kit-test.log"; }
echo "logs.sh: $OUT"
