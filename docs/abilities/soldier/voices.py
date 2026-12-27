"""The Soldier kit's sounds against the mixer's 32 voices and its 8 cues a frame (A6, 2026-12-24): a fight of
sixteen bodies within hearing for 20 s, four of them Soldiers using his kit with the sound sets of
sound_sets.toml (three in Action, one a musketeer in First Person), twelve others fighting with today's
patches, everybody's steps; every hit heard on its struck body (the decision since her kit: a hit is heard on
every struck body within hearing). 200 runs with seeded randomness. Her voices2.py's model and its mixer's
rules (a voice lasts its patch's length over its pitch; the nearest 8 of a frame's cues start, the rest are
dropped; past 32 voices the quietest is stolen), with his kit in place of hers.

    python3 -I voices.py > voices.txt
"""
import random
import statistics

FPS, SECS = 60.0, 20.0
L = {'slash_swing': .130, 'slash_hit': .1225, 'pierce_hit': .0485, 'shield_wood': .1145, 'shield_iron': .1425,
     'gunshot': .396, 'ram': .1675, 'crack': .0613, 'blunt_swing': .135, 'blunt_hit': .107, 'boon_land': .315,
     'boon_end': .233, 'dash': .250, 'land': .120, 'launch': .100, 'click': .015, 'parry': .1825, 'stagger': .181,
     'swing': .160, 'hit': .111, 'cast': .300, 'impact': .129, 'step': .060, 'burst': .395}


def cue(out, t, patch, pitch):
    out.append((t, L[patch] / pitch))


def blow(rng, out, t, swing, hit, land_p=0.6, heavy_hit=None):
    for p, k in swing:
        cue(out, t, p, k)
    landed = rng.random() < land_p
    if landed:
        w = t + rng.uniform(0.0, 0.12)
        for p, k in hit:
            cue(out, w, p, k)
    elif rng.random() < 0.25:                         # blocked by a shield: wood and iron
        w = t + rng.uniform(0.0, 0.12)
        cue(out, w, 'shield_wood', 1.1)
        cue(out, w, 'shield_iron', 1.0)
    return landed


def soldier(rng, out):
    t = rng.uniform(0, 1)
    ready = {'bash': rng.uniform(0, 4), 'mighty': rng.uniform(0, 6), 'illusion': rng.uniform(0, 6), 'break': rng.uniform(0, 30)}
    downs = []
    while t < SECS:
        if t >= ready['break'] and rng.random() < 0.3:
            s = t + 0.2
            if blow(rng, out, s, [('slash_swing', 0.85), ('blunt_swing', 0.9)], [('slash_hit', 0.8), ('crack', 1.0), ('boon_end', 0.62)]):
                out.append((s + 12.0, L['boon_land'] / 1.6))
            ready['break'] = t + 30
            t = s + 0.5
            continue
        if t >= ready['mighty'] and rng.random() < 0.4:
            cue(out, t, 'dash', 0.55)
            s = t + 0.35
            blow(rng, out, s, [('slash_swing', 0.62), ('blunt_swing', 0.70)], [('slash_hit', 0.55), ('blunt_hit', 0.60)])
            cue(out, s + 0.10, 'land', 0.75)
            ready['mighty'] = t + 6
            t = s + 0.6
            continue
        if t >= ready['illusion'] and rng.random() < 0.3:
            cue(out, t, 'launch', 0.8)
            s = t + 0.15
            cue(out, s, 'slash_swing', 0.95)
            cue(out, s, 'launch', 1.2)
            for k in range(rng.randint(0, 3)):
                cue(out, s + 0.1 + 0.05 * k, 'slash_hit', 1.15)
            ready['illusion'] = t + 6
            t = s + 0.3
            continue
        if t >= ready['bash'] and rng.random() < 0.5:
            s = t + 0.15
            if blow(rng, out, s, [('blunt_swing', 0.85)], [('blunt_hit', 0.85), ('shield_wood', 1.0)]):
                if rng.random() < 0.4:
                    cue(out, s + 0.05, 'stagger', 1.0)
            ready['bash'] = t + 4
            t = s + 0.4
            continue
        # the chain: one, two or three stages
        n = rng.choice([1, 2, 2, 3, 3, 3])
        s = t
        for k in range(n):
            if k == 0:
                s += 0.15
                blow(rng, out, s, [('slash_swing', 1.0)], [('slash_hit', 1.0)])
                s += 0.10
            elif k == 1:
                s += 0.15
                blow(rng, out, s, [('slash_swing', 1.12)], [('slash_hit', 1.06)])
                s += 0.10
            else:
                cue(out, s, 'dash', 0.62)
                s += 0.30
                if blow(rng, out, s, [('slash_swing', 0.70), ('blunt_swing', 0.80)], [('slash_hit', 0.62), ('blunt_hit', 0.70)]):
                    if not any(abs(s - d) < 10 for d in downs) or len(downs) < 2:
                        downs.append(s)
                        cue(out, s + 0.36, 'land', 0.70)
                        cue(out, s + 0.36, 'blunt_hit', 0.55)
                        cue(out, s + 1.6, 'dash', 1.6)
                s += 0.45
        t = s + rng.uniform(0.3, 0.9)
        # the guard held now and then: a foe's blow on it
        if rng.random() < 0.25:
            cue(out, t, 'blunt_swing', 0.7)
            for k in range(rng.randint(0, 2)):
                w = t + 0.3 + 0.8 * k
                cue(out, w, 'shield_wood', rng.choice([1.1, 0.85, 1.3]))
                cue(out, w, 'shield_iron', rng.choice([1.0, 0.8, 1.2]))
            t += 1.2


def musketeer(rng, out):
    t = rng.uniform(0, 1)
    while t < SECS:
        cue(out, t, 'gunshot', 1.0)
        if rng.random() < 0.5:
            cue(out, t + 0.02, 'pierce_hit', 0.85)
        else:
            cue(out, t + 0.03, 'pierce_hit', 1.4)
        for at, p, k in ((0.05, 'click', 0.8), (0.45, 'dash', 2.2), (0.95, 'ram', 1.0), (1.35, 'ram', 1.0), (1.75, 'ram', 1.0),
                         (2.50, 'click', 0.6), (2.58, 'click', 0.9)):
            cue(out, t + at, p, k)
        t += 2.85 + rng.uniform(0.0, 1.0)


LH = {'fire_charge': .340, 'fire_release': .218, 'fire_impact': .287, 'fire_out': .197, 'silence_land': .264}
L.update(LH)


# Her kit's Sorceress, copied from ../sorceress/voices2.py (A4) unchanged, for the fight with both kits.
def sorceress(rng, out, near):
    """One Sorceress casting her kit for SECS (20 Hz-free: the cast times in seconds)."""
    t = rng.uniform(0, 1)
    ready = {'fireball': rng.uniform(0, 8), 'burst': rng.uniform(0, 2.5), 'bolt': 0.0, 'seal': rng.uniform(0, 35),
             'quick': rng.uniform(0, 20), 'staff': rng.uniform(0, 3)}
    while t < SECS:
        if t >= ready['quick']:
            out += [(t, L['boon_land'] / 1.2), (t, L['dash'] / 1.35)]
            ready['quick'] = t + 20.0
            t += 0.1
            continue
        if t >= ready['seal'] and rng.random() < 0.5:
            s = t + 0.406
            out += [(t, 0.406), (s, L['silence_land'])] + [(s, L['blunt_hit'] / 0.8)] * min(3, rng.randint(1, 5))
            ready['seal'] = t + 35.0
            t = s + 0.1
            continue
        if t >= ready['fireball']:
            r = t + 0.406
            fly = rng.uniform(0.2, 0.8)
            out += [(t, 0.406), (r, L['fire_release'] / 0.75), (r, L['fire_impact'] / 1.6), (r, min(fly, L['fire_charge'] / 0.55)),
                    (r + fly, L['fire_impact'] / 0.8), (r + fly, L['burst'])] + [(r + fly, L['fire_impact'] / 1.25)] * min(3, rng.randint(0, 5))
            ready['fireball'] = t + 8.0
            t = r + 0.05
            continue
        if t >= ready['burst'] and near:
            r = t + 0.203
            out += [(t, 0.203), (r, L['fire_release'] / 0.9), (r, L['dash'] / 0.8)] + [(r, L['fire_impact'] / 1.2)] * min(3, rng.randint(0, 4))
            ready['burst'] = t + 2.5
            t = r + 0.05
            continue
        if t >= ready['staff'] and near and rng.random() < 0.3:
            s = t + 0.156
            out += [(s, L['blunt_swing'] / 1.15)] + ([(s, L['blunt_hit'] / 1.1)] if rng.random() < 0.6 else [])
            ready['staff'] = t + 0.6
            t = t + 0.53
            continue
        if t >= ready['bolt']:
            r = t + 0.203
            fly = rng.uniform(0.1, 0.4)
            out += [(t, 0.203), (r, L['fire_release'] / 1.15), (r + fly, L['fire_impact'] / 1.1)]
            ready['bolt'] = t + 1.2
            t = r + 0.05
            continue
        t += 0.05


def other(rng, out):
    t = rng.uniform(0, 1)
    melee = rng.random() < 0.6
    while t < SECS:
        if melee:
            out.append((t + 0.15, L['swing']))
            if rng.random() < 0.5:
                out.append((t + 0.15, L['hit']))
            if rng.random() < 0.08:
                out += [(t + 0.15, L['parry']), (t + 0.15, L['slash_swing'] / 1.2), (t + 0.2, L['slash_hit'] / 1.2)]
            t += rng.uniform(0.8, 1.4)
        else:
            out += [(t, L['cast']), (t + 0.2, L['launch']), (t + 0.5, L['impact'])]
            t += rng.uniform(1.0, 1.8)


def steps(rng, out):
    t = rng.uniform(0, 0.2)
    while t < SECS:
        if rng.random() < 0.5:
            out.append((t, L['step']))
        t += 0.213


def run(seed, both=False):
    rng = random.Random(seed)
    cues = []
    for _ in range(3):
        soldier(rng, cues)
    musketeer(rng, cues)
    if both:
        for _ in range(4):
            sorceress(rng, cues, near=rng.random() < 0.6)
        for _ in range(2):
            cues += [(float(s) + 0.001 * k, L['fire_impact'] / 1.7) for s in range(1, int(SECS)) for k in range(1)]
    for _ in range(8 if both else 12):
        other(rng, cues)
    for _ in range(16):
        steps(rng, cues)
    cues = [c for c in cues if c[0] < SECS]
    by_frame = {}
    for c in cues:
        by_frame.setdefault(int(c[0] * FPS), []).append(c)
    started, dropped, most = [], 0, 0
    for cs in by_frame.values():
        most = max(most, len(cs))
        started += cs[:8]
        dropped += max(0, len(cs) - 8)
    ev = sorted([(s, 1) for s, d in started] + [(s + d, -1) for s, d in started])
    level, samples, i = 0, [], 0
    for ms in range(int(SECS * 1000)):
        t = ms / 1000
        while i < len(ev) and ev[i][0] <= t:
            level += ev[i][1]
            i += 1
        samples.append(level)
    return samples, dropped, most, len(cues)


def main():
    report(False)
    report(True)


def report(both):
    means, p99s, peaks, overs, drops, mosts, counts = [], [], [], [], [], [], []
    for seed in range(200):
        s, d, m, n = run(seed, both)
        means.append(statistics.mean(s))
        peaks.append(max(s))
        s2 = sorted(s)
        p99s.append(s2[int(len(s2) * 0.99)])
        overs.append(sum(1 for v in s if v > 32) / len(s) * 100)
        drops.append(d)
        mosts.append(m)
        counts.append(n)
    print('Sixteen bodies in hearing for 20 s, ' + ('four Soldiers (one a musketeer) and four Sorceresses (her model), eight others' if both else 'four of them Soldiers (one a musketeer in First Person)') + ', 200 runs:')
    print(f'  cues started a second: {statistics.mean(counts) / SECS:.0f}')
    print(f'  voices playing at once: mean {statistics.mean(means):.1f}, 99th percentile {statistics.mean(p99s):.1f}, the most in any run {max(peaks)}')
    print(f'  time with more than 32 wanted (a quieter voice is stolen): {statistics.mean(overs):.2f} % (worst run {max(overs):.2f} %)')
    print(f'  cues wanted in one frame: the most {max(mosts)}; dropped by the cap of 8: {statistics.mean(drops):.1f} a run (worst {max(drops)})')


if __name__ == '__main__':
    main()
