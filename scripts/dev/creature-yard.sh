#!/usr/bin/env bash
# creature-yard.sh: creatures that stand on no map, to be walked up to and fought (docs/CONTENT.md
# 7.10). The dungeon as it is committed, in a scratch copy whose posts are given other creatures
# (the entities of the .bsp are text at its end: no map tool is needed and no map is changed), a
# zone of one's own on it, no hub, no account.
#
#   scripts/dev/creature-yard.sh up [--swap OLD=NEW,OLD=NEW] [--post KEY@X,Y,Z,YAW]... [--port N] [--dir DIR]
#                                      [-- ZONE ARGS...]
#   scripts/dev/creature-yard.sh client [--port N] [--dir DIR] [-- CLIENT ARGS...]
#   scripts/dev/creature-yard.sh down [--dir DIR]
#
# The gate's shield-bearer is an ogre by default, the hall's three cutthroats goblins, the stair's
# two venomers skeletons; `-- --squads --recruits ironclad,ironclad` lends companions. What happens is
# recorded in DIR/replay (gm-client --replay FILE --maps-dir DIR). `--post` stands one more where it
# says: ogre@-1400,0,0,180 is before the entry, and comes for whoever arrives. Binaries: target/release, or --bin DIR.
set -euo pipefail
cd "$(dirname "$0")/../.."
what="${1:?creature-yard: up, client or down}"; shift
swap="shieldbearer=ogre,cutthroat=goblin,venomer=skeleton" posts="" port=26990 dir="${TMPDIR:-/tmp}/gm-creature-yard" bin=target/release
while (($#)); do
  case "$1" in
    --swap) swap="$2"; shift 2 ;;
    --post) posts+="$2 "; shift 2 ;;
    --port) port="$2"; shift 2 ;;
    --dir) dir="$2"; shift 2 ;;
    --bin) bin="$2"; shift 2 ;;
    --) shift; break ;;
    *) echo "creature-yard: what is $1?" >&2; exit 2 ;;
  esac
done

case "$what" in
  up)
    mkdir -p "$dir/replay"
    cp assets/maps/built/dungeon.lit "$dir/"
    : > "$dir/zone.der"          # an earlier zone's certificate is not this one's
    python3 -I - assets/maps/built/dungeon.bsp "$dir/dungeon.bsp" "$swap" "$posts" <<'PY'
import struct, sys
src, dst, swap, posts = sys.argv[1:]
data = bytearray(open(src, "rb").read())
at, size = struct.unpack_from("<2i", data, 4)       # the first lump: the entities, as text
text = data[at:at + size].decode("latin-1")
for pair in filter(None, swap.split(",")):
    old, new = pair.split("=")
    text, n = text.replace(f'"creature" "{old}"', f'"creature" "{new}"'), text.count(f'"creature" "{old}"')
    print(f"creature-yard: {n} of {old} are {new}")
more = ""
for post in posts.split():
    key, at = post.split("@")
    x, y, z, yaw = at.split(",")
    more += f'{{\n"classname" "gm_creature"\n"origin" "{x} {y} {z}"\n"angle" "{yaw}"\n"creature" "{key}"\n"encounter" "yard"\n}}\n'
new = text.replace("\0", "").encode("latin-1") + more.encode() + b"\0"
struct.pack_into("<2i", data, 4, len(data), len(new))
open(dst, "wb").write(data + new)
PY
    "$bin/gm-server" --map "$dir/dungeon.bsp" --content assets/content --listen "127.0.0.1:$port" --cert-out "$dir/zone.der" \
      --wild --arrive-at-entry --replay-dir "$dir/replay" --replay-mb-per-hour 200 "$@" > "$dir/zone.log" 2>&1 < /dev/null &
    echo $! > "$dir/zone.pid"
    for _ in $(seq 100); do [[ -s "$dir/zone.der" ]] && break; sleep 0.1; done
    kill -0 "$(cat "$dir/zone.pid")" || { tail -5 "$dir/zone.log" >&2; exit 1; }
    echo "creature-yard: a zone on 127.0.0.1:$port; walk in with: $0 client --port $port --dir $dir"
    ;;
  client)
    exec "$bin/gm-client" --connect "127.0.0.1:$port" --cert "$dir/zone.der" --maps-dir "$dir" "$@"
    ;;
  down)
    kill "$(cat "$dir/zone.pid")"
    ;;
  *) echo "creature-yard: up, client or down" >&2; exit 2 ;;
esac
