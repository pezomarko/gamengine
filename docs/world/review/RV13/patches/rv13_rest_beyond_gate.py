"""RV13, A: where does a body get up that fell inside the valley (rest.rs `rest_place_for`:
the nearest rest place on the plane, whatever stands between; with a fighter within 1,536 u
of it, another within 1,536 u more)? Counts the points of the valley's outline whose rest
place lies outside the outline (beyond a gate).

args: valley/spawns.csv pair/entities.map.txt six/spawns.csv pair/world-curves.json
"""
import csv, json, math, re, sys

valley_spawns, pair_entities, six_spawns, curves = sys.argv[1:5]
AS_NEAR = 1536.0
places = {}
with open(valley_spawns) as f:
    for row in csv.DictReader(f):
        key = (row.get("rest") or "").strip()
        if key and not key.startswith("from:"):
            places.setdefault("valley:" + key, []).append((float(row["x_u"]), float(row["y_u"])))
text = open(pair_entities).read()
for block in re.findall(r"\{([^{}]*)\}", text):
    kv = dict(re.findall(r'"([^"]+)"\s+"([^"]*)"', block))
    key = kv.get("rest", "").strip()
    if kv.get("classname") == "gm_spawn" and key and not key.startswith("from:") and "origin" in kv:
        x, y, _ = (float(v) for v in kv["origin"].split())
        places.setdefault("pair:" + key, []).append((x, y))
by_zone = {}
with open(six_spawns) as f:
    for row in csv.DictReader(f):
        by_zone.setdefault(row["zone"], []).append((float(row["x_u"]), float(row["y_u"])))
for zone, pts in by_zone.items():
    places.setdefault("six:" + zone, []).extend(pts)
mid = {k: (sum(p[0] for p in v) / len(v), sum(p[1] for p in v) / len(v)) for k, v in places.items()}

outline = json.load(open(curves))["zones"]["mv"]["u"]
poly = [(float(p[0]), float(p[1])) for p in outline]


def inside(x, y):
    n, c = len(poly), False
    for i in range(n):
        (x1, y1), (x2, y2) = poly[i], poly[(i + 1) % n]
        if (y1 > y) != (y2 > y) and x < (x2 - x1) * (y - y1) / (y2 - y1) + x1:
            c = not c
    return c


out = {k: m for k, m in mid.items() if not inside(*m)}
inn = {k: m for k, m in mid.items() if inside(*m)}
print("rest places: %d, inside the valley's outline %d (%s)" % (len(mid), len(inn), " ".join(sorted(inn))))
gates = {"narrows": (83473.0, 48867.0), "pass": (50464.0, 96003.0)}
for g, (gx, gy) in gates.items():
    near = sorted((math.hypot(gx - m[0], gy - m[1]), k) for k, m in mid.items())[:4]
    print("gate %-8s nearest rest places: %s" % (g, ", ".join("%s %.0f u (%s)" % (k, d, "in" if k in inn else "OUT") for d, k in near)))

xs = [p[0] for p in poly]
ys = [p[1] for p in poly]
STEP = 128
total = plain = fought = 0
worst = {}
x = math.floor(min(xs) / STEP) * STEP
count_x = int((max(xs) - x) // STEP) + 1
y0 = math.floor(min(ys) / STEP) * STEP
count_y = int((max(ys) - y0) // STEP) + 1
for i in range(count_x):
    px = x + i * STEP
    for j in range(count_y):
        py = y0 + j * STEP
        if not inside(px, py):
            continue
        total += 1
        d = sorted((math.hypot(px - m[0], py - m[1]), k) for k, m in mid.items())
        if d[0][1] in out:
            plain += 1
            w = worst.setdefault(d[0][1], [0, None, 1e18])
            w[0] += 1
            gd = min(math.hypot(px - g[0], py - g[1]) for g in gates.values())
            if gd < w[2]:
                w[1], w[2] = (px, py, d[0][0], d[1][1], d[1][0]), gd
        elif any(k in out and dd <= d[0][0] + AS_NEAR for dd, k in d[1:]):
            fought += 1
print("points of the outline every %d u: %d; nearest rest place OUTSIDE the outline: %d (%.2f %%); only with a fight at the nearest (as near, +%d u): %d more" % (
    STEP, total, plain, 100.0 * plain / max(total, 1), AS_NEAR, fought))
for k, (n, at, gd) in sorted(worst.items()):
    print("  %-22s takes %5d points; nearest such point to a gate: (%.0f, %.0f), %.0f u from %s, the nearest valley one %s at %.0f u; %.0f u from the gate" % (
        k, n, at[0], at[1], at[2], k, at[3], at[4], gd))
