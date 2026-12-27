"""The Soldier's kit on its time lines, in ticks at 64 Hz (the arena, the dungeon) and 20 Hz (the
town, where the practice ground is), from the rows themselves (A6, team Abilities, designer seat,
2026-12-24). Read-only on the repository; the rules are those of ../sorceress/timeline.py (A4), with
the blow's hit-stop, the chain (mover.rs try_activate: a chain's next stage pressed in the recovery
cuts it short at once), the firearm (mover.rs reload_step: an empty magazine reloads by itself
from the tick after the shot) and the two rules for "heavy" compared over every melee row.

    python3 -I timeline.py ABILITIES_TOML > timeline.txt
"""
import sys
import tomllib

KIT = ['sword', 'sword_2', 'sword_3', 'thrust', 'shield_bash', 'shield_wall', 'overhead', 'illusion_slash',
       'break_armor', 'fists', 'fists_2', 'musket', 'carbine', 'kick', 'knife', 'drill']
NAMES = {'sword': 'Sword', 'sword_2': 'Backcut', 'sword_3': 'Downcut', 'thrust': 'Thrust', 'shield_bash': 'Shield Bash',
         'shield_wall': 'Shield Wall', 'overhead': 'Mighty Strike', 'illusion_slash': 'Illusion Slash',
         'break_armor': 'Break Armor', 'fists': 'Fists', 'fists_2': 'Hook', 'musket': 'Musket', 'carbine': 'Carbine',
         'kick': 'Kick', 'knife': 'Knife', 'drill': 'Drill (the sparring partner)'}
RATES = (64, 20)


def ticks(ms, hz):
    return -(-ms * hz // 1000)


def ms(t, hz):
    return t * 1000.0 / hz


def arc_of(r):
    for st in r.get('step', []):
        if 'melee_arc' in st:
            return st['melee_arc']
    return None


def knock_on_hit(r):
    for st in r.get('step', [])[1:]:
        s = st.get('apply_status')
        if s and s['status'] in ('knockdown', 'launched'):
            return True
    return False


def main():
    rows = {r['key']: r for r in tomllib.load(open(sys.argv[1], 'rb'))['ability']}
    print('Each line: ticks at 64 Hz | 20 Hz and the milliseconds they are. S is the press tick.\n')
    for key in KIT:
        r = rows[key]
        name = NAMES.get(key, key)
        print(f'== {name} (`{key}`): cooldown {r.get("cooldown_ms", 0)} ms ({ticks(r.get("cooldown_ms", 0), 64)} | '
              f'{ticks(r.get("cooldown_ms", 0), 20)} t), interrupt {r.get("interrupt", "never")}, moves at {r.get("move_scale", 1.0)}x'
              + (f', chain to {r["chain"]["next"]} within {r["chain"]["window_ms"]} ms' if 'chain' in r else ''))
        for st in r.get('step', []):
            if 'melee_arc' in st:
                m = st['melee_arc']
                d = m['damage']
                print(f'  arc {m["reach"]} u x {m["arc"]} deg, half height {m["half_height"]}; {d["amount"]} {d["type"]}, knockback '
                      f'{d["knockback"]}, stagger {d["stagger"]}; up to {m.get("max_targets", 1)} (falloff {m.get("cleave_falloff", 1.0)}); '
                      f'parryable {m.get("parryable", True)}; assist {m.get("assist", 0)}; hit-stop {m.get("hit_stop_ms", 0)} ms')
                for hz in RATES:
                    w, a, rec, hs = tuple(ticks(m[k], hz) for k in ('windup_ms', 'active_ms', 'recovery_ms')) + (ticks(m.get('hit_stop_ms', 0), hz),)
                    print(f'  {hz} Hz: WINDUP S..S+{w - 1} ({w} t, {ms(w, hz):.1f} ms), SWING S+{w}..S+{w + a - 1} ({a} t, {ms(a, hz):.1f} ms: '
                          f'the strike is S+{w}), RECOVER S+{w + a}..S+{w + a + rec - 1} ({rec} t, {ms(rec, hz):.1f} ms), script {w + a + rec} t '
                          f'({ms(w + a + rec, hz):.1f} ms); hit-stop {hs} t ({ms(hs, hz):.1f} ms)')
            elif 'apply_status' in st:
                s = st['apply_status']
                print(f'  on hit: {s["status"]} {s["duration_ms"]} ms = {ticks(s["duration_ms"], 64)} | {ticks(s["duration_ms"], 20)} t '
                      f'(magnitude {s.get("magnitude", 1)}); a second within 10 s half, a third nothing (MODES.md 4.5) if a control')
            elif 'projectile' in st:
                p = st['projectile']
                at = st.get('at_ms', 0)
                life = p['lifetime_ms']
                print(f'  bolt at {at} ms: {p["speed"]} u/s, r {p["radius"]}, {life} ms of life ({p["speed"] * life / 1000:.0f} u), '
                      f'gravity {p.get("gravity", 0)}, spawn {p.get("spawn")}, pierce {p.get("pierce", 0)}; {p["damage"]["amount"]} '
                      f'{p["damage"]["type"]}, knockback {p["damage"]["knockback"]}, stagger {p["damage"]["stagger"]}')
                for hz in RATES:
                    t = ticks(at, hz)
                    if t == 0:
                        print(f'    {hz} Hz: the shot on S (a one-tick script: CAST for tick S only)')
                    else:
                        print(f'    {hz} Hz: CAST S..S+{t - 1} ({t} t, {ms(t, hz):.1f} ms), release S+{t}, script ends S+{t}')
                for d in (208, 450, 600, 1000):
                    f = d / p['speed']
                    print(f'    flight to {d} u: {f * 1000:.1f} ms = {f * 64:.2f} ticks at 64 Hz, {f * 20:.2f} at 20 Hz')
                for o in p.get('on_hit', []):
                    if 'status' in o:
                        s = o['status']
                        print(f'    on hit: {s["status"]} {s["duration_ms"]} ms = {ticks(s["duration_ms"], 64)} | {ticks(s["duration_ms"], 20)} t, magnitude {s["magnitude"]}')
            elif 'guard' in st:
                g = st['guard']
                print(f'  guard: {g}')
        f = r.get('firearm')
        if f:
            for hz in RATES:
                c, rl = ticks(f['cycle_ms'], hz), ticks(f['reload_ms'], hz)
                if f['magazine'] == 1:
                    per = 1 + rl
                    print(f'  {hz} Hz: shot on S, the reload from S+1 to S+{rl} ({rl} t, {ms(rl, hz):.1f} ms), the next shot S+{per} '
                          f'({ms(per, hz):.1f} ms after; the cycle {c} t is inside it)')
                else:
                    mag = f['magazine']
                    span = (mag - 1) * c
                    print(f'  {hz} Hz: a shot every {c} t ({ms(c, hz):.1f} ms: {1000 / ms(c, hz):.2f} a second) held; {mag} in the magazine: '
                          f'the last at S+{span} ({ms(span, hz):.0f} ms), the reload {rl} t ({ms(rl, hz):.0f} ms)')
        print()
    # the fastest chain
    print('== the chain at its fastest (each stage pressed on the first tick of the one before\'s recovery):')
    for hz in RATES:
        t = 0
        line = []
        for key in ('sword', 'sword_2', 'sword_3'):
            m = arc_of(rows[key])
            w, a, rec = (ticks(m[k], hz) for k in ('windup_ms', 'active_ms', 'recovery_ms'))
            line.append(f'{NAMES[key]} pressed S+{t}, strikes S+{t + w} ({ms(t + w, hz):.0f} ms)')
            last = (t, w, a, rec)
            t = t + w + a
        s, w, a, rec = last
        line.append(f'its recovery ends S+{s + w + a + rec - 1} ({ms(s + w + a + rec, hz):.0f} ms)')
        print(f'  {hz} Hz: ' + '; '.join(line))
    print('  the slowest: each pressed on the last tick of the window (400 ms after the recovery ends)')
    # heavy, two rules
    print('\n== "heavy" over every melee row: IDENTITY.md 1.4 (heavy, wind-up >= 300 or knockback >= 220) against the')
    print('   proposal (heavy, wind-up >= 250, or a knockdown or launch on hit); light: wind-up <= 120 ms')
    for key, r in rows.items():
        m = arc_of(r)
        if not m or r['step'][0].get('melee_arc') is None:
            continue
        ident = r.get('heavy', False) or m['windup_ms'] >= 300 or m['damage']['knockback'] >= 220
        prop = r.get('heavy', False) or m['windup_ms'] >= 250 or knock_on_hit(r)
        light = m['windup_ms'] <= 120 and not prop
        tag = 'heavy' if prop else ('light' if light else 'medium')
        if ident != prop or key in KIT:
            print(f'  {key:14s} wind-up {m["windup_ms"]:4d} knockback {m["damage"]["knockback"]:4d} heavy-flag {str(r.get("heavy", False)):5s} '
                  f'hit-stop {m.get("hit_stop_ms", 0):3d} | IDENTITY {"heavy" if ident else "-":5s} | proposal {tag}'
                  f'{"   <- differ" if ident != prop else ""}')


if __name__ == '__main__':
    main()
