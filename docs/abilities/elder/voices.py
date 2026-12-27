"""A8 (2026-12-25): the Elder kit's sounds against the mixer's 32 voices and the 8 cues a frame (SOUND.md 4), in
a fight of sixteen bodies with four Elders in it, each playing her kit as fast as its cooldowns allow at random
phases (seeded): the Wand at its 0.7 s, Mend at its 2 s, Purify at 10 s, a field at 15 s (Briar) or 40 s (the
Spring) with 11 pulses and up to three bodies pricked a pulse (`most` 3), Regen on eight bodies healed on every
zone second (`most` 2 a frame), a lift now and then (`most` 3). A voice lasts its patch's length over its pitch.
200 runs of 60 s at 60 frames a second. Counts her kit's voices only; the first two kits' figures are the
Soldier's voices.txt (mean 12.0, 99th percentile 23.1, most 39 with both kits).

    python3 -I voices.py > voices.txt
"""
import random

FPS = 60
LEN = {'cast': 0.300, 'blunt_swing': 0.135, 'blunt_hit': 0.107, 'launch': 0.20, 'boon_land': 0.315, 'boon_end': 0.233,
       'heal_rise': 0.430, 'grass_charge': 0.340, 'grass_hit': 0.058, 'grass_wither': 0.400, 'thorn_burst': 0.348,
       'spring_bubble': 0.188, 'cleanse_lift': 0.2435, 'book_block': 0.099, 'page_flutter': 0.109}


def run(seed):
    rnd = random.Random(seed)
    T = 60 * FPS
    cues = [[] for _ in range(T)]     # per frame: (patch, pitch, group-for-most)

    def at(t, patch, pitch, group=None):
        f = int(t * FPS)
        if 0 <= f < T:
            cues[f].append((patch, pitch, group))

    for e in range(4):
        t = rnd.uniform(0, 1.0)
        while t < 60:                                  # the Wand
            at(t, 'cast', 2.0); at(t + 0.15, 'blunt_swing', 1.85); at(t + 0.15, 'launch', 1.4); at(t + 0.22, 'blunt_hit', 1.25)
            t += 0.7 + rnd.uniform(0, 0.8)
        t = rnd.uniform(0, 2.0)
        while t < 60:                                  # Mend
            at(t, 'cast', 2.0); at(t + 0.15, 'boon_land', 1.45); at(t + 0.25, 'heal_rise', 1.0)
            t += 2.0 + rnd.uniform(0, 2.0)
        t = rnd.uniform(0, 10)
        while t < 60:                                  # Purify, two lifts
            at(t, 'cast', 1.5); at(t + 0.2, 'cleanse_lift', 0.8); at(t + 0.2, 'heal_rise', 0.8)
            for _ in range(rnd.randint(0, 2)):
                at(t + 0.2, 'cleanse_lift', 1.0, 'lift')
            t += 10 + rnd.uniform(0, 5)
        t = rnd.uniform(0, 15)
        briar = e % 2 == 0
        while t < 60:                                  # a field
            if briar:
                at(t, 'grass_charge', 1.13); at(t + 0.3, 'thorn_burst', 1.0)
                for k in range(11):
                    if k:
                        at(t + 0.3 + k, 'grass_hit', 0.8)
                    for _ in range(3):
                        at(t + 0.3 + k, 'grass_hit', 1.15, 'caught')
                at(t + 10.3, 'grass_wither', 1.0)
                t += 15 + rnd.uniform(0, 3)
            else:
                at(t, 'cast', 1.0); at(t + 0.3, 'heal_rise', 0.75); at(t + 0.3, 'spring_bubble', 0.9)
                for k in range(1, 11):
                    at(t + 0.3 + k, 'spring_bubble', 1.0)
                at(t + 10.3, 'boon_end', 0.9)
                t += 40 + rnd.uniform(0, 3)
    for s in range(60):                                # Regen: eight bodies healed on each zone second
        for _ in range(8):
            at(s + 0.001, 'heal_rise', 1.3, 'regen')
    alive, counts, dropped, over = [], [], 0, 0
    most = {'caught': 3, 'regen': 2, 'lift': 3}
    for f in range(T):
        alive = [end for end in alive if end > f]
        seen = {}
        started = 0
        for patch, pitch, group in cues[f]:
            if group:
                seen[group] = seen.get(group, 0) + 1
                if seen[group] > most[group]:
                    continue
            if started >= 8:
                dropped += 1
                continue
            started += 1
            alive.append(f + int(LEN[patch] / pitch * FPS) + 1)
        n = len(alive)
        if n > 32:
            over += 1
        counts.append(n)
    return counts, dropped, over


def main():
    allc, drops, overs = [], [], 0
    for seed in range(200):
        c, d, o = run(seed)
        allc += c
        drops.append(d)
        overs += o
    allc.sort()
    mean = sum(allc) / len(allc)
    p99 = allc[int(0.99 * len(allc))]
    print(f'her kit, four Elders in a fight, 200 runs of 60 s: voices mean {mean:.1f}, 99th percentile {p99}, most {allc[-1]}; '
          f'frames over 32: {overs / len(allc):.2%}; cues dropped by the 8-a-frame cap: {sum(drops) / len(drops):.1f} a run')
    print('with the first two kits\' (the Soldier\'s voices.txt: both kits mean 12.0, 99th 23.1, most 39) beside it, the sum of the means '
          f'is {mean + 12.0:.1f} of 32')


main()
