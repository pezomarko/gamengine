"""A8 (2026-12-25): every tick of the Elder's kit at 64 Hz and 20 Hz, from the rows themselves
(assets/content/abilities.toml of the checkout given), as the zone rounds them (milliseconds round up
to whole ticks, gm-content), and the two clocks of a field: its pulses (its spawn tick, then every
interval: zone.rs `pulse_areas`) and Regen's heals (the zone's whole seconds: `pulse_dots`).

    python3 -I timeline.py the checkout > timeline.txt
"""
import math
import sys
import tomllib

KIT = ['wand', 'mend', 'brace', 'purify', 'briar', 'sanctuary', 'grass_blow', 'knife', 'dispel']


def ticks(ms, hz):
    return math.ceil(ms * hz / 1000 - 1e-9)


def main():
    rows = {r['key']: r for r in tomllib.load(open(sys.argv[1] + '/assets/content/abilities.toml', 'rb'))['ability']}
    print('# ELDER-KIT.md part 1: her rows as ticks. S is the press tick; a cast is in CAST for S..S+n-1 and')
    print('# releases on S+n. ms -> ticks rounded up.')
    for k in KIT:
        r = rows[k]
        st = r['step'][0]
        head = f"{k} ({r.get('name')}): cooldown {r.get('cooldown_ms', 0)} ms, focus {r.get('focus', r.get('focus_share', '-'))}, " \
               f"move x{r.get('move_scale', 1.0)}, interrupt {r.get('interrupt', '-')}, aspect {r.get('aspect', '-')}"
        print(head)
        if 'guard' in st:
            print(f"   guard: {st['guard']}")
            continue
        if 'melee_arc' in st:
            m = st['melee_arc']
            for hz in (64, 20):
                w, a, rc = ticks(m['windup_ms'], hz), ticks(m['active_ms'], hz), ticks(m['recovery_ms'], hz)
                print(f"   {hz} Hz: wind-up S..S+{w - 1} ({w} t, {w * 1000 / hz:.1f} ms), active S+{w}..S+{w + a - 1} ({a} t), "
                      f"recovery {rc} t ({rc * 1000 / hz:.1f} ms); hold {m.get('hit_stop_ms')} ms = {ticks(m.get('hit_stop_ms', 0), hz)} t")
            print(f"   reach {m['reach']} arc {m['arc']} damage {m['damage']}")
            continue
        at = st.get('at_ms', 0)
        for hz in (64, 20):
            n = ticks(at, hz)
            print(f"   {hz} Hz: cast S..S+{n - 1} ({n} t, {n * 1000 / hz:.1f} ms), release S+{n}")
        if 'projectile' in st:
            p = st['projectile']
            sp = p['speed']
            print(f"   bolt: {sp} u/s, radius {p['radius']}, gravity {p['gravity']}, life {p['lifetime_ms']} ms "
                  f"({sp * p['lifetime_ms'] / 1000:.0f} u), damage {p['damage']}, on_hit {p.get('on_hit', '-')}")
            for d in (140, 320, 500):
                t = d / sp
                print(f"     to {d} u: {t * 1000:.0f} ms = {t * 64:.1f} t at 64 Hz, {t * 20:.1f} t at 20 Hz")
        if 'area_effect' in st:
            a = st['area_effect']
            dur, iv = a.get('duration_ms', 0), a.get('interval_ms', 0)
            print(f"   area: {a['shape']} at {a['origin']}, duration {dur} ms, interval {iv} ms, effects {a.get('effects')}, "
                  f"damage {a.get('damage', '-')}, max {a['max_targets']}, los {a['requires_los']}, exclude_actor {a['exclude_actor']}")
            for hz in (64, 20):
                if dur == 0:
                    echo = ticks(100, hz)
                    print(f"     {hz} Hz: one pulse at the release; on the wire {echo} t after it (the 100 ms echo)")
                    continue
                D, I = ticks(dur, hz), ticks(iv, hz)
                pulses = [k * I for k in range(0, D // I + 1)]
                print(f"     {hz} Hz: {len(pulses)} pulses at release + {pulses} t; removed at release + {pulses[-1]} t "
                      f"({pulses[-1] * 1000 / hz:.0f} ms)")
    # The two clocks in a field, at 20 Hz: a field released on a tick not a whole second.
    print()
    print('# Two clocks (ELDER-KIT.md 0.7 item 5): a field released at zone tick R; its pulses at R + 20 k (20 Hz);')
    print('# Regen heals on whole seconds (tick % 20 == 0). For R = 1173 (T4\'s Briar Patch):')
    R = 1173
    p = [R + 20 * k for k in range(11)]
    h = [t for t in range(R, R + 230) if t % 20 == 0]
    print(f'   pulses {p}')
    print(f'   heals  {h}')
    print(f'   so each heal comes {(h[0] - R) % 20} ticks ({((h[0] - R) % 20) * 50} ms) after a pulse; Regen 1.5 s from the last pulse: '
          f'a body that steps out after a pulse is healed {len([t for t in h if p[-1] < t <= p[-1] + 30])} more times')


main()
