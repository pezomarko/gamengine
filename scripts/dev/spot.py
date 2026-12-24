#!/usr/bin/env python3
"""A place in a built map by what stands there, never by a coordinate: DIST units in front
of the first entity of CLASS that is KEY=VALUE (`gm_creature encounter=yard`, `gm_altar =`),
the way it looks, and the yaw to face it: `X,Y,Z YAW`, as `gm-hub --place` takes it. UP (1
when left out) lifts the place over the entity's own height: a creature's post is a body's
middle, a shrine stands on the floor (40). A place without room for a body is not taken: the
zone puts whoever enters at its spawn.

    scripts/dev/spot.py assets/maps/built/town.bsp gm_creature encounter=yard 110
    scripts/dev/spot.py assets/maps/built/dungeon.bsp gm_shrine = 56 40
"""
import math
import re
import sys

bsp, cls, want, dist = sys.argv[1], sys.argv[2], sys.argv[3], float(sys.argv[4])
up = float(sys.argv[5]) if len(sys.argv) > 5 else 1.0
with open(bsp, "rb") as f:
    data = f.read()
# The entities are one lump of text; the world's own is its first.
start = data.rfind(b"{", 0, data.find(b"worldspawn"))
text = data[start:data.find(b"\0", start)].decode("latin1")
key, _, value = want.partition("=")
for entity in re.findall(r"\{([^{}]*)\}", text):
    kv = dict(re.findall(r'"([^"]+)"\s+"([^"]*)"', entity))
    if kv.get("classname") != cls or (key and kv.get(key) != value):
        continue
    x, y, z = map(float, kv["origin"].split())
    angle = float(kv.get("angle", 270))
    look = math.radians(angle)
    print(f"{x + math.cos(look) * dist:.0f},{y + math.sin(look) * dist:.0f},{z + up:.0f} {(angle + 180) % 360:.0f}")
    break
else:
    sys.exit(f"spot: no {cls} {want} in {bsp}")
