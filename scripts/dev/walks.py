#!/usr/bin/env python3
"""How smoothly bodies walk and turn, from a trace of the real client (CLIENT.md 9.2).

  cargo build --release -p gm-client --features trace
  GM_TRACE_BODIES=walk.trace target/release/gm-client ...
  scripts/dev/walks.py walk.trace [--name PART] [--from SECS] [--to SECS] [--each]
  scripts/dev/walks.py --own TRACE...
  scripts/dev/walks.py --why TRACE... [--name PART]

Of what was drawn, for every body (or, by default, for every name in it):
  twitch   turns of more than half a degree taken back within 300 ms, a minute; and the
           same of the yaw the zone told (`told`), which is what the drawing starts from
  jerk     the 99th hundredth of how fast the drawn turn's speed changes from frame to
           frame, in degrees a second
  break    frames where the stride's phase is more than a tenth from where the pace of
           the frames round it would have it, outside a change of stance, a minute
  switch   changes of stance on foot (stand, run, in the air) while the zone has the body
           at one steady speed, a minute
  uneven   how far the drawn speed over 50 ms strays from the speed the zone has it at,
           in hundredths of that speed (root of the mean square), while that is steady

--own splits what the own body did on the run: in the open, and within 300 ms of running
into something (its velocity under 95 hundredths of its full speed). Two runs meet different
numbers of walls and shoulders, and a touch turns a body whichever way it is drawn: compare
the open with the open, and the twitches a touch.

--why sorts every twitch into one of three, a minute: `look`, the look the zone told of the
body was taken back too, by half as much at least (it follows somebody with its eyes); `act`,
it turned to its aim for a blow, a cast or a parry within those 300 ms, or back from one, or
was struck; `bare`, neither: only the drawing turned. A duelist's looks and acts are honest;
of somebody who walks and fights nobody a `look` is its mind's fault, and a `bare` one is
always a fault.
"""
import argparse, bisect, math, sys
from collections import defaultdict

HALF_DEG, BACK_SECS = 0.5, 0.300
FEET = {0, 1, 2}  # idle, run, air (gm_core::sim::anim)


def unwrap(yaws):
    out, turn = [], 0.0
    for i, y in enumerate(yaws):
        if i:
            d = y - yaws[i - 1]
            turn += 360.0 if d < -180 else -360.0 if d > 180 else 0.0
        out.append(y + turn)
    return out


def twitches(ts, yaws):
    """The turning points b with a < b < c, c - a <= 0.3 s, and more than half a degree
    each way."""
    ys, found, n = unwrap(yaws), [], len(ts)
    # The turning points of the line, small wiggles left out (a zigzag of half a degree).
    pivots, low, high, way = [], 0, 0, 0
    for i in range(1, n):
        if ys[i] > ys[high]: high = i
        if ys[i] < ys[low]: low = i
        if way >= 0 and ys[high] - ys[i] > HALF_DEG:
            if way > 0: pivots.append(high)
            way, low = -1, i
        elif way <= 0 and ys[i] - ys[low] > HALF_DEG:
            if way < 0: pivots.append(low)
            way, high = 1, i
    for b in pivots:
        first = bisect.bisect_left(ts, ts[b] - BACK_SECS)
        for a in range(b - 1, first - 1, -1):
            if abs(ys[b] - ys[a]) <= HALF_DEG: continue
            end = bisect.bisect_right(ts, ts[a] + BACK_SECS)
            up = ys[b] > ys[a]
            if any((ys[b] - ys[c] if up else ys[c] - ys[b]) > HALF_DEG for c in range(b + 1, end)):
                found.append(ts[b])
            break
    return found


class Body:
    def __init__(self, name):
        self.name, self.t, self.at, self.told, self.yaw = name, [], [], [], []
        self.anim, self.phase, self.speed = [], [], []
        self.zone = []  # (tick, x, y, yaw, anim)
        self.vel = []


def read(path):
    names, bodies, frames, hz_seen = {}, {}, [], []
    came = defaultdict(list)
    now = tick = 0.0
    for line in open(path, errors="replace"):
        f = line.split()
        if not f: continue
        try:
            if f[0] == "F":
                now, tick = float(f[1]), float(f[3]); frames.append(now)
            elif f[0] == "N":
                if len(f) > 2: names[int(f[1])] = " ".join(f[2:])  # (one who left has none any more)
            elif f[0] == "S":
                came[int(f[3])].append((int(f[2]), float(f[4]), float(f[5]), float(f[7]), int(f[8])))
                if not hz_seen or hz_seen[-1][1] != int(f[2]): hz_seen.append((float(f[1]), int(f[2])))
            elif f[0] == "B":
                i = int(f[1]); b = bodies.setdefault(i, Body(names.get(i, f"#{i}")))
                b.name = names.get(i, b.name)
                b.t.append(now); b.at.append((float(f[2]), float(f[3]))); b.told.append(float(f[5]))
                b.yaw.append(float(f[6])); b.anim.append(int(f[7])); b.phase.append(float(f[8])); b.speed.append(float(f[9]))
                b.vel.append(math.hypot(float(f[10]), float(f[11])))
        except (ValueError, IndexError):
            continue  # the last line of a client that was stopped
    for i, b in bodies.items(): b.zone = came.get(i, [])
    # The zone's rate, as its snapshots came: the middle of what every second of them says.
    rates = sorted((k1 - k0) / (s1 - s0) for (s0, k0), (s1, k1) in zip(hz_seen, hz_seen[40:]) if s1 > s0 and k1 > k0)
    hz = rates[len(rates) // 2] if rates else 0.0
    return bodies, frames, hz


def measure(b, hz, lo, hi):
    keep = [i for i, t in enumerate(b.t) if lo <= t <= hi]
    if len(keep) < 30: return None
    cut = slice(keep[0], keep[-1] + 1)
    t, at, anim, phase = b.t[cut], b.at[cut], b.anim[cut], b.phase[cut]
    # Minutes the body was in sight (it may leave and come back).
    gaps = [max(0.0, t[i] - t[i - 1]) for i in range(1, len(t))]
    secs = sum(g for g in gaps if g < 1.0)
    if secs < 3.0: return None
    out = {"secs": secs, "twitch": len(twitches(t, b.yaw[cut])), "told": len(twitches(t, b.told[cut]))}
    ys = unwrap(b.yaw[cut])
    rate = [(ys[i] - ys[i - 1]) / g if 0 < (g := gaps[i - 1]) < 0.5 else 0.0 for i in range(1, len(ys))]
    jerk = sorted(abs(rate[i] - rate[i - 1]) for i in range(1, len(rate)))
    out["jerk"] = jerk[int(len(jerk) * 0.99)] if jerk else 0.0
    # The true speed: from the drawn places a second and a half round, which no jitter of a
    # tick or two reaches.
    def pace(i, half):
        a, z = bisect.bisect_left(t, t[i] - half), min(bisect.bisect_right(t, t[i] + half), len(t)) - 1
        if z <= a or t[z] - t[a] < half: return None
        return math.dist(at[a], at[z]) / (t[z] - t[a])
    whole = [pace(i, 0.75) for i in range(len(t))]
    def steady(i):
        v = whole[i]
        if v is None or v < 15.0: return False
        halves = [pace(j, 0.3) for j in (bisect.bisect_left(t, t[i] - 0.45), min(bisect.bisect_left(t, t[i] + 0.45), len(t) - 1))]
        return all(h is not None and abs(h - v) < 0.25 * v for h in halves)
    even = [steady(i) for i in range(len(t))]
    out["steady"] = sum(g for i, g in enumerate(gaps, 1) if even[i] and g < 1.0)
    out["switch"] = sum(1 for i in range(1, len(t)) if even[i] and anim[i] != anim[i - 1] and {anim[i], anim[i - 1]} <= FEET)
    # The stride: where the phase is against the pace of the half second round it.
    breaks = 0
    steps = [((phase[i] - phase[i - 1] + 0.5) % 1.0) - 0.5 for i in range(1, len(t))]
    for i in range(1, len(t)):
        if anim[i] != anim[i - 1] or anim[i] != 1 or gaps[i - 1] > 0.5: continue
        a, z = bisect.bisect_left(t, t[i] - 0.25), bisect.bisect_right(t, t[i] + 0.25) - 1
        near = sorted(steps[j - 1] / gaps[j - 1] for j in range(max(a, 1), z + 1) if gaps[j - 1] > 0)
        if near and abs(steps[i - 1] - near[len(near) // 2] * gaps[i - 1]) > 0.1: breaks += 1
    out["break"] = breaks
    # The drawn speed over 50 ms against it.
    off, slow = [], 0
    for i in range(len(t)):
        if not even[i]: continue
        z = bisect.bisect_left(t, t[i] + 0.05)
        if z >= len(t) or z == i or t[z] - t[i] > 0.15: continue
        v = math.dist(at[i], at[z]) / (t[z] - t[i])
        off.append((v / whole[i] - 1.0) ** 2)
    out["uneven"] = 100.0 * math.sqrt(sum(off) / len(off)) if off else float("nan")
    out["speed"] = sorted(v for v, e in zip(whole, even) if e)[sum(even) // 2] if any(even) else 0.0
    return out


def own(paths):
    print(f"{'the own body on the run':34s} {'open s':>7s} {'twitches':>9s} {'jerk 50th':>10s} {'95th':>6s} {'touches':>8s} {'twitches':>9s}")
    for path in paths:
        b = next((b for b in read(path)[0].values() if b.name == "own"), None)
        ran = sorted(v for v, a in zip(b.vel, b.anim) if a == 1 and v > 150) if b else []
        if not ran: print(f"{path}: the own body never ran"); continue
        full = ran[len(ran) // 2]
        off = [t for t, v, a in zip(b.t, b.vel, b.anim) if a != 1 or v < 0.95 * full]
        def is_open(t):
            i = bisect.bisect_left(off, t - 0.3)
            return i == len(off) or off[i] > t + 0.3
        free, ys = [is_open(t) for t in b.t], unwrap(b.yaw)
        gaps = [y - x for x, y in zip(b.t, b.t[1:])]
        rate = [(ys[i + 1] - ys[i]) / g if g > 0 else 0.0 for i, g in enumerate(gaps)]
        jerk = sorted(abs(rate[i] - rate[i - 1]) for i in range(1, len(rate)) if free[i] and free[i + 1]) or [float("nan")]
        found = twitches(b.t, b.yaw); there = sum(map(is_open, found))
        touches, last = 0, -9.0
        for t, v, a in zip(b.t, b.vel, b.anim):
            if a == 1 and v < 0.95 * full:
                touches += t - last > 0.3; last = t
        print(f"{path.split('/')[-1]:34s} {sum(g for g, f in zip(gaps, free) if f and g < 0.5):7.1f} {there:9d} {jerk[len(jerk) // 2]:10.0f} "
              f"{jerk[int(len(jerk) * 0.95)]:6.0f} {touches:8d} {len(found) - there:9d}")


def taken_back(ts, ys, t):
    """The widest turn within 300 ms round `t` that was taken back: the lesser of its two legs."""
    a, z = bisect.bisect_left(ts, t - BACK_SECS), bisect.bisect_right(ts, t + BACK_SECS)
    best = 0.0
    for sign in (1.0, -1.0):
        line = [sign * y for y in ys[a:z]]
        for k in range(1, len(line) - 1):
            best = max(best, min(line[k] - min(line[:k]), line[k] - min(line[k + 1:])))
    return best


def why(paths, part):
    print(f"{'whose twitches, a minute':34s} {'secs':>6s} {'look':>6s} {'act':>6s} {'bare':>6s} {'(over 3 degrees)':>18s}")
    all_of = defaultdict(lambda: [0.0, defaultdict(list)])
    for path in paths:
        for b in read(path)[0].values():
            if part.lower() not in b.name.lower() or len(b.t) < 30: continue
            secs, kinds = all_of[b.name]
            all_of[b.name][0] = secs + sum(z - a for a, z in zip(b.t, b.t[1:]) if z - a < 1.0)
            ys, told = unwrap(b.yaw), unwrap(b.told)
            for t in twitches(b.t, b.yaw):
                size = taken_back(b.t, ys, t)
                near = b.anim[bisect.bisect_left(b.t, t - BACK_SECS):bisect.bisect_right(b.t, t + BACK_SECS)]
                kind = "look" if taken_back(b.t, told, t) >= 0.5 * size else "act" if set(near) - FEET else "bare"
                kinds[kind].append(size)
    for name, (secs, kinds) in sorted(all_of.items()):
        if not secs: continue
        n = [60.0 * len(kinds[k]) / secs for k in ("look", "act", "bare")]
        wide = " ".join(f"{60.0 * sum(d > 3.0 for d in kinds[k]) / secs:5.1f}" for k in ("look", "act", "bare"))
        print(f"{name[:34]:34s} {secs:6.1f} {n[0]:6.1f} {n[1]:6.1f} {n[2]:6.1f} {wide:>18s}")


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("trace", nargs="+"); p.add_argument("--own", action="store_true"); p.add_argument("--why", action="store_true"); p.add_argument("--name", default=""); p.add_argument("--each", action="store_true")
    p.add_argument("--from", dest="lo", type=float, default=0.0); p.add_argument("--to", dest="hi", type=float, default=1e9)
    a = p.parse_args()
    if a.own: return own(a.trace)
    if a.why: return why(a.trace, a.name)
    a.trace = a.trace[0]
    bodies, frames, hz = read(a.trace)
    if len(frames) < 2: sys.exit("no frames in it")
    seen = [f for f in frames if a.lo <= f <= a.hi]
    dts = sorted(y - x for x, y in zip(seen, seen[1:]))
    print(f"{a.trace}: {len(seen)} frames in {seen[-1] - seen[0]:.1f} s ({len(seen) / max(seen[-1] - seen[0], 1e-9):.0f} fps, "
          f"the middle frame {1000 * dts[len(dts) // 2]:.1f} ms, the 99th {1000 * dts[int(len(dts) * 0.99)]:.1f}), zone at {hz:.1f} Hz")
    rows = defaultdict(list)
    for i, b in sorted(bodies.items()):
        if a.name.lower() not in b.name.lower(): continue
        m = measure(b, hz, a.lo, a.hi)
        if m: rows[f"{b.name} #{i}" if a.each else b.name].append(m)
    print(f"{'body':28s} {'n':>2s} {'secs':>6s} {'speed':>6s} {'twitch/m':>9s} {'told/m':>7s} {'jerk':>6s} {'break/m':>8s} {'switch/m':>9s} {'uneven%':>8s}")
    for name, ms in rows.items():
        secs = sum(m["secs"] for m in ms); steady = sum(m["steady"] for m in ms)
        per = lambda k, s=secs: 60.0 * sum(m[k] for m in ms) / s if s else 0.0
        un = [(m["uneven"], m["steady"]) for m in ms if m["uneven"] == m["uneven"]]
        uneven = math.sqrt(sum(u * u * s for u, s in un) / sum(s for _, s in un)) if sum(s for _, s in un) else float("nan")
        speed = max(m["speed"] for m in ms)
        print(f"{name[:28]:28s} {len(ms):2d} {secs:6.1f} {speed:6.1f} {per('twitch'):9.1f} {per('told'):7.1f} {max(m['jerk'] for m in ms):6.0f} "
              f"{per('break'):8.1f} {per('switch', steady):9.1f} {uneven:8.1f}")


if __name__ == "__main__":
    main()
