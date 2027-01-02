#!/usr/bin/env bash
# creature-yard.sh: creatures that stand on no map, to be walked up to and fought (docs/CONTENT.md
# 7.10). The dungeon as it is committed, in a scratch copy whose posts are given other creatures
# (the entities of the .bsp are text at its end: no map tool is needed and no map is changed), a
# zone of one's own on it, no hub, no account.
#
#   scripts/dev/creature-yard.sh up [--swap OLD=NEW,OLD=NEW] [--post KEY@X,Y,Z,YAW[,FIGHT]]... [--bare]
#                                      [--open DOOR,DOOR] [--host IP] [--port N] [--dir DIR] [--no-replay] [-- ZONE ARGS...]
#   scripts/dev/creature-yard.sh client [--host IP] [--port N] [--dir DIR] [-- CLIENT ARGS...]
#   scripts/dev/creature-yard.sh push USER@PC --host IP [--port N] [--dir DIR]
#   scripts/dev/creature-yard.sh down [--dir DIR]
#
# The gate's shield-bearer is an ogre by default, the hall's three cutthroats goblins, the stair's
# two venomers skeletons; `-- --squads --recruits ironclad,ironclad` lends companions. What happens is
# recorded in DIR/replay (gm-client --replay FILE --maps-dir DIR). `--post` stands one more where it
# says, a fight of its own or one with the others of its FIGHT: ogre@-1400,0,0,180 is before the
# entry, and comes for whoever arrives. `--bare` takes the map's own posts away, the Warden's too:
# a swapped creature keeps its post's fight and is called by its name ("the cutthroats are back").
# `--open door_hall,door_antechamber` leaves those doors out, so that no key is needed between the
# rooms. Binaries: target/release, or --bin DIR.
#
# For another Linux machine of the network: `up --host` with this one's address there (the zone goes
# on when the terminal is closed), then `push`: ~/Downloads/gamengine-creatures/ on that machine, with
# `play` to start. A zone that was started again has another certificate: push again.
set -euo pipefail
cd "$(dirname "$0")/../.."
what="${1:?creature-yard: up, client, push or down}"; shift
swap="shieldbearer=ogre,cutthroat=goblin,venomer=skeleton" posts="" bare="" open="" host=127.0.0.1 port=26990 replay=1 to="" dir="${TMPDIR:-/tmp}/gm-creature-yard" bin=target/release
if [[ "$what" == push ]]; then to="${1:?creature-yard: push to whom? USER@PC}"; shift; fi
while (($#)); do
  case "$1" in
    --swap) swap="$2"; shift 2 ;;
    --post) posts+="$2 "; shift 2 ;;
    --bare) bare=1; shift ;;
    --open) open="$2"; shift 2 ;;
    --host) host="$2"; shift 2 ;;
    --no-replay) replay=""; shift ;;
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
    python3 -I - assets/maps/built/dungeon.bsp "$dir/dungeon.bsp" "$swap" "$posts" "$open" "$bare" <<'PY'
import re, struct, sys
src, dst, swap, posts, doors, bare = sys.argv[1:]
data = bytearray(open(src, "rb").read())
at, size = struct.unpack_from("<2i", data, 4)       # the first lump: the entities, as text
text = data[at:at + size].decode("latin-1")
for pair in filter(None, swap.split(",")):
    old, new = pair.split("=")
    text, n = text.replace(f'"creature" "{old}"', f'"creature" "{new}"'), text.count(f'"creature" "{old}"')
    print(f"creature-yard: {n} of {old} are {new}")
if bare:
    text, n = re.subn(r'\{[^{}]*"classname" "gm_creature"[^{}]*\}\n?', "", text)
    print(f"creature-yard: {n} posts of the map are empty")
for door in filter(None, doors.split(",")):
    text, n = re.subn(r'\{[^{}]*"key" "%s"[^{}]*\}\n?' % re.escape(door), "", text)
    print(f"creature-yard: {door} " + ("is open" if n else "is no door of the map"))
more = ""
for i, post in enumerate(posts.split()):
    key, at = post.split("@")
    x, y, z, yaw, *fight = at.split(",")
    more += f'{{\n"classname" "gm_creature"\n"origin" "{x} {y} {z}"\n"angle" "{yaw}"\n"creature" "{key}"\n"encounter" "{fight[0] if fight else f"post{i}"}"\n}}\n'
new = text.replace("\0", "").encode("latin-1") + more.encode() + b"\0"
struct.pack_into("<2i", data, 4, len(data), len(new))
open(dst, "wb").write(data + new)
PY
    args=(--wild --arrive-at-entry)
    [[ -z "$replay" ]] || args+=(--replay-dir "$dir/replay" --replay-mb-per-hour 200)
    setsid nohup "$bin/gm-server" --map "$dir/dungeon.bsp" --content assets/content --listen "$host:$port" --cert-out "$dir/zone.der" \
      "${args[@]}" "$@" > "$dir/zone.log" 2>&1 < /dev/null &
    echo $! > "$dir/zone.pid"
    for _ in $(seq 100); do [[ -s "$dir/zone.der" ]] && break; sleep 0.1; done
    kill -0 "$(cat "$dir/zone.pid")" || { tail -5 "$dir/zone.log" >&2; exit 1; }
    echo "creature-yard: a zone on $host:$port; walk in with: $0 client --host $host --port $port --dir $dir"
    ;;
  client)
    exec "$bin/gm-client" --connect "$host:$port" --cert "$dir/zone.der" --maps-dir "$dir" "$@"
    ;;
  push)
    [[ "$host" != 127.* ]] || { echo "creature-yard: push wants --host, the address the zone listens on" >&2; exit 2; }
    [[ -s "$dir/zone.der" ]] && kill -0 "$(cat "$dir/zone.pid")" || { echo "creature-yard: no zone runs from $dir" >&2; exit 1; }
    # Links, followed by tar: nothing is copied here. The map is this zone's own, in a directory
    # of its own, and so are the settings (the person's, as they are at the first start) and the cache.
    made="$dir/bundle/gamengine-creatures"
    mkdir -p "$made/yard"
    ln -sfn "$(realpath "$bin/gm-client")" "$made/gm-client"
    ln -sfn "$PWD/assets" "$made/assets"
    for f in dungeon.bsp dungeon.lit zone.der; do ln -sfn "$(realpath "$dir/$f")" "$made/yard/$f"; done
    cat > "$made/play" <<EOF
#!/usr/bin/env bash
# The creature yard at $host:$port (made by scripts/dev/creature-yard.sh push).
#   ./play                    the soldier with the sword
#   ./play --build ironclad   another of: blade ironclad frostweaver shade mender musketeer shaman
cd "\$(dirname "\$(readlink -f "\$0")")" || exit 1
mine="\${XDG_CONFIG_HOME:-\$HOME/.config}/gamengine/settings.toml"
[[ -f settings.toml || ! -f "\$mine" ]] || cp "\$mine" settings.toml
exec ./gm-client --connect "$host:$port" --cert yard/zone.der --maps-dir yard --settings settings.toml \\
  --cache-dir cache --name "\${USER:-player}" --build blade "\$@"
EOF
    chmod +x "$made/play"
    # Laid over what is there: a settings file and a cache stay.
    tar -chzf - -C "$dir/bundle" gamengine-creatures | ssh "$to" 'mkdir -p ~/Downloads && tar -xzf - -C ~/Downloads'
    echo "creature-yard: on $to:  ~/Downloads/gamengine-creatures/play"
    ;;
  down)
    kill "$(cat "$dir/zone.pid")"
    ;;
  *) echo "creature-yard: up, client, push or down" >&2; exit 2 ;;
esac
