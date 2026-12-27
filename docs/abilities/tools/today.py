"""Today's state of every ability, derived from the tables and the client rules read at
main 01c8fb99 (see AUDIT.md "How today's cells were derived")."""
import math, sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from gamedata import *

def ticks(ms, hz):
    return (ms * hz + 999) // 1000

def tms(ms):
    """'150 ms = 10 t @64 / 3 t @20'"""
    if ms is None: return None
    return f"{ms} ms ({ticks(ms,64)} t at 64 Hz, {ticks(ms,20)} t at 20 Hz)"

CLIPS = {c['key']: c for c in ANIMS['clip']}
PLAYS = ANIMS['play']
STRIKE = {k: (round(c['strike'] * 30) / 30 if 'strike' in c else None) for k, c in CLIPS.items()}

def rows(state, hold, ability):
    """The rows a stance plays (gm-model clips.rs ClipSet::plays): the ability's own, else the
    hold's own, else any hold's. `state` is 'blow' for the three stances of a swing."""
    own = [p for p in PLAYS if p.get('ability') == ability and p['state'] == state and 'model' not in p]
    if own: return own, 'own row'
    held = [p for p in PLAYS if p['state'] == state and p.get('hold') == hold and 'ability' not in p and 'model' not in p]
    if held: return held, f'the {hold} hold\'s row'
    anyh = [p for p in PLAYS if p['state'] == state and 'hold' not in p and 'ability' not in p and 'model' not in p]
    if anyh: return anyh, 'any hold\'s row'
    return [], None

def choose(rs, windup_s):
    best = None
    for p in rs:
        s = STRIKE.get(p['clip'])
        off = abs(math.log(s / windup_s)) if (windup_s and windup_s > 0 and s) else float('inf')
        if best is None or off < best[0]: best = (off, p)
    return best[1] if best else None

def steps(a):
    out = []
    for s in a.get('step', []):
        v = [k for k in s if k != 'at_ms'][0]
        out.append((s.get('at_ms', 0), v, s[v]))
    return out

def verb_ms(v, d):
    if v == 'melee_arc': return d['windup_ms'] + d['active_ms'] + d['recovery_ms']
    if v == 'move_self':
        for k in ('dash', 'charge'):
            if k in d: return d[k]['duration_ms']
    return 0

def script_ms(a):
    return max([at + verb_ms(v, d) for at, v, d in steps(a)] + [0])

def stance(a):
    st = steps(a)
    if a['slot'] == 'guard':
        g = a['step'][0]['guard']
        return 'parry' if 'parry' in g else 'guard'
    at, v, d = st[0]
    if v == 'melee_arc': return 'blow'
    if v == 'move_self':
        if 'dash' in d or 'charge' in d: return 'dash'
        if 'leap' in d: return 'leap'
        return 'blink'
    return 'cast'

def windup_s(a, hz):
    at, v, d = steps(a)[0]
    if v == 'melee_arc':
        return (ticks(at, hz) + ticks(d['windup_ms'], hz)) / hz
    return ticks(at, hz) / hz

def clip_for(a, hold, off_hold='empty'):
    st = stance(a)
    key = a['key']
    if st in ('guard', 'parry'):
        h = off_hold if off_hold != 'empty' else hold
        rs, why = rows(st, h, key)
        if off_hold != 'empty' and (not rs or why == "any hold's row"):
            return 'procedural guard (the left hand holds a thing with no row: the shield arm pose)'
        p = choose(rs, None)
        return f"`{p['clip']}`" + (f" on the `{p['legs']}` legs" if p.get('legs') else '') if p else 'procedural guard'
    if st == 'blow':
        rs, why = rows('blow', hold, key)
        if not rs: return 'procedural blow (no row for this hold)'
        p = choose(rs, windup_s(a, 64))
        return f"`{p['clip']}`" + (' (own row)' if why == 'own row' else '')
    if st == 'dash':
        extra = ''
        if script_ms(a) > max(d[k]['duration_ms'] for at, v, d in steps(a) if v == 'move_self' for k in d if k in ('dash','charge')):
            rs, why = rows('cast', hold, key)
            p = choose(rs, windup_s(a, 64))
            extra = f"; then the cast stance for the rest of the script: `{p['clip']}`" if p else ''
        return 'procedural dash (no clip)' + extra
    # cast, leap, blink
    rs, why = rows('cast', hold, key)
    p = choose(rs, windup_s(a, 64))
    c = f"`{p['clip']}`" + (' (own row)' if why == 'own row' else '') if p else 'procedural cast'
    if script_ms(a) == 0:
        c += ' for one tick only (the script is one tick long): no motion is seen'
    if st == 'leap': c += '; then `air` (Jump_Loop) until it lands'
    return c

def describe_steps(a):
    out = []
    for at, v, d in steps(a):
        if v == 'melee_arc':
            dmg = d['damage']
            out.append(f"at {at}: melee arc {d['reach']} u x {d['arc']} deg, {dmg['amount']} {dmg['type']}"
                       + (f", up to {d['max_targets']} targets" if d.get('max_targets',1) > 1 else '')
                       + ('' if d.get('parryable', True) else ', unparryable'))
        elif v == 'projectile':
            dmg = d['damage']
            extra = []
            if d.get('count', 1) > 1: extra.append(f"x{d['count']}")
            if d.get('pierce'): extra.append(f"through {d['pierce']}")
            for t in d.get('on_hit', []):
                if 'status' in t: extra.append(f"on hit {t['status']['status']}")
                if 'area' in t: extra.append(f"on hit an area {shape_txt(t['area']['shape'])}")
            out.append(f"at {at}: bolt {d['speed']} u/s r {d['radius']}, {dmg['amount']} {dmg['type']}" + (', ' + ', '.join(extra) if extra else ''))
        elif v == 'area_effect':
            dur = d.get('duration_ms', 0)
            eff = ', '.join(sorted({e['status'] for e in d.get('effects', [])}))
            dm = d.get('damage')
            out.append(f"at {at}: area {shape_txt(d['shape'])} at {origin_txt(d['origin'])}"
                       + (f", {dm['amount']} {dm['type']}" if dm else '')
                       + (f", {eff}" if eff else '')
                       + (f", lasts {dur} ms (pulse {d.get('interval_ms')} ms)" if dur else ', one pulse')
                       + (f", strikes {d['delay_ms']} ms after it is placed" if d.get('delay_ms') else ''))
        elif v == 'apply_status':
            out.append(f"at {at}: {d['status']} on {d.get('target')} {d.get('duration_ms')} ms")
        elif v == 'move_self':
            k = [x for x in d if x not in ('iframes_ms','cancel')][0]; m = d[k]
            desc = {'dash': lambda m: f"dash {m['speed']} u/s for {m['duration_ms']} ms",
                    'charge': lambda m: f"charge {m['speed']} u/s for {m['duration_ms']} ms" + (', stops on what it meets' if m.get('stop_on_hit') else ''),
                    'leap': lambda m: f"leap {m['forward']} u/s forward, {m['up']} u/s up",
                    'blink': lambda m: f"blink {m['distance']} u along the facing"}[k](m)
            out.append(f"at {at}: {desc}" + (f", untouchable {d['iframes_ms']} ms" if d.get('iframes_ms') else '') + ('; cuts a recovery' if d.get('cancel') == 'recovery' else ''))
        elif v == 'guard':
            g = d
            if 'block' in g: out.append(f"guard: block {g['block']['arc']} deg, {int(g['block']['mitigation']*100)}%" + (', stops bolts' if g['block']['stops_projectiles'] else ''))
            else: out.append(f"guard: parry {g['parry']['arc']} deg, window {g['parry']['window_ms']} ms, whiff {g['parry']['whiff_recovery_ms']} ms; on success stagger and a riposte arc")
    return out

def shape_txt(s):
    k = list(s)[0]; v = s[k]
    if k == 'cylinder': return f"cylinder r {v['radius']} h {v['height']}"
    if k == 'sphere': return f"sphere r {v['radius']}"
    if k == 'cone': return f"cone {v['length']} u x {2*v['half_angle']} deg"
    return f"{k} {v}"

def origin_txt(o):
    if isinstance(o, str): return {'self_feet': 'the feet', 'impact': 'the impact'}.get(o, o)
    if 'aim' in o: return f"the aim point (within {o['aim']} u)"
    if 'weapon' in o: return f"the weapon offset {o['weapon']}"
    return str(o)

def area_wire_radius(d):
    s = d['shape']; k = list(s)[0]; v = s[k]
    if k in ('cylinder', 'sphere'): return v['radius']
    if k == 'cone': return v['length']
    return max(v['half_extents'])

def harmful(d):
    BOONS = {'haste','fortify','regen','stealth','fury'}
    if d.get('damage') and d['damage']['amount'] > 0: return True
    return any(e.get('target') != 'actor' and e['status'] not in BOONS and e['status'] != 'cleanse' for e in d.get('effects', []))

def statuses_applied(a):
    out = []
    for at, v, d in steps(a):
        if v == 'apply_status': out.append((d['status'], d.get('target')))
        if v == 'area_effect':
            out += [(e['status'], e.get('target')) for e in d.get('effects', [])]
        if v == 'projectile':
            for t in d.get('on_hit', []):
                if 'status' in t: out.append((t['status']['status'], t['status'].get('target')))
                if 'area' in t: out += [(e['status'], e.get('target')) for e in t['area'].get('effects', [])]
        if v == 'guard' and 'parry' in d:
            for t in d['parry'].get('on_success', []):
                if 'status' in t: out.append((t['status']['status'], 'attacker'))
    seen, res = set(), []
    for s in out:
        if s not in seen: seen.add(s); res.append(s)
    return res

TINT = {'stagger': 'darkened to half (and the STAGGER stance: the procedural reel with the `hit` clip laid over)',
        'root': 'darkened to half', 'taunt': 'flushed red', 'haste': 'brightened by 1.35',
        'knockdown': 'the DOWN stance (a procedural pose on the ground)',
        'launched': 'the DOWN stance, lifted by the zone\'s movement',
        'stealth': 'not sent to anybody further than its magnitude (256 u) and never past the PVS; drawn as usual within it',
        'chill': 'nothing on the body; at three stacks Freeze applies Root, which darkens the body to half for 1 s',
        'shock': 'nothing (it lasts one tick)',
        'cleanse': 'nothing (instant, never stored, never on the wire)', 'dispel': 'nothing (instant, never stored, never on the wire)'}

def status_today(st):
    t = TINT.get(st)
    return t if t else 'nothing on the body (the own HUD chip with its picture only)'

def effect_today(a):
    st = stance(a); out = []
    for at, v, d in steps(a):
        if v == 'melee_arc':
            out.append(f"wind-up: the wedge on the floor ({d['reach']} u x {d['arc']} deg, filling as the wind-up runs, in the side's colour: own (1.0, 0.93, 0.72), friend (0.45, 0.72, 1.0), anybody else (1.0, 0.36, 0.20)); swing: the slash band at chest height sweeping the arc, white at its leading edge (at least 0.10 s, gone 0.24 s after)" if (at, v) == steps(a)[0][:2] else
                       f"a second arc at {at} ms draws nothing (only a script's first step is drawn: `swing_of`)")
        elif v == 'projectile':
            INK = {'fire': '(1.0, 0.42, 0.10)', 'water': '(0.30, 0.55, 1.0)', 'grass': '(0.35, 0.80, 0.30)', 'electric': '(1.0, 0.90, 0.20)',
                   'ground': '(0.62, 0.50, 0.34)', 'air': '(0.85, 0.95, 1.0)'}
            ty = d['damage']['type']
            ink = f"its element's ring colour {INK[ty]}" if ty in INK else 'steel (0.92, 0.94, 1.0)'
            if d['damage']['amount'] == 0: ink += ' (a zero packet of blunt: steel)'
            txt = (f"own: a tracer from the hand, a streak and a glinting head, in {ink}, radius {d['radius']}; "
                   f"another's: the zone's bolt, a streak and head in the default amber (1.0, 0.72, 0.25) at radius 3 and a small pale box")
            if d['speed'] >= 10000: txt += '; a dark mark where it meets the world (20 s)'
            for t in d.get('on_hit', []):
                if 'area' in t:
                    ar = t['area']
                    txt += f"; at the impact an area disc of {area_wire_radius(ar)} u, {'orange' if harmful(ar) else 'green'}, with its burst (0.35 s), seen for the 100 ms echo"
            out.append(txt)
        elif v == 'area_effect':
            r = area_wire_radius(d); col = 'orange (1.0, 0.5, 0.12): harmful' if harmful(d) else 'green (0.25, 0.9, 0.45): helpful'
            k = list(d['shape'])[0]
            shape_note = f" (a cone of {2*d['shape']['cone']['half_angle']} deg is drawn as a full disc of its length)" if k == 'cone' else ''
            when = (f"seen from its placing through the {d['delay_ms']} ms delay, then the pulse" if d.get('delay_ms') else
                    (f"lies for {d['duration_ms']} ms" if d.get('duration_ms') else 'seen for the 100 ms echo after its one pulse'))
            out.append(f"a disc of {r} u{shape_note} on the floor at {origin_txt(d['origin'])}, {col}, rim and an outward ring; the burst (a wall 30 u high, 0.35 s) when first seen; {when}")
        elif v == 'apply_status':
            pass
        elif v == 'move_self':
            out.append('none')
        elif v == 'guard':
            out.append('none (a blow of the own hand that a guard takes whole says "Blocked" in grey)')
    if not out: out.append('none of its own')
    return '; '.join(out)

def cues_today(a):
    st = stance(a); fv = steps(a)[0][1]
    use, hit = [], []
    if st == 'blow':
        use.append("own: `swing` when the script starts (the predicted `Action::Swing`, at the wind-up's first tick, not the strike); another's: `swing` when its stance turns to SWING (the strike)")
    if st == 'cast':
        has_proj = any(v == 'projectile' for _, v, _ in steps(a))
        has_area = any(v == 'area_effect' for _, v, _ in steps(a))
        if has_proj or has_area:
            u = "own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick)"
            if has_proj: u += "; `launch` at the bolt's first sample (the own at the listener, a round trip after the release)"
            use.append(u)
        else:
            use.append("own: nothing (an `ApplyStatus` makes no action the cues hear); another's: `cast` only if the one-tick CAST happens to be in a snapshot")
    if st == 'dash':
        use.append("own: nothing (the own dash is not a cue); another's: `dash` when its stance turns to DASH")
        if any(v == 'melee_arc' for _, v, _ in steps(a)):
            use.append("own: `swing` at the closing arc (its wind-up is 0, so this is the strike)")
    if st == 'leap':
        use.append("own and another's: nothing at the take-off; `land` when it comes down")
    if st == 'blink':
        use.append("own: nothing; another's: `cast` only if the one-tick CAST is in a snapshot")
    if st in ('guard',):
        use.append('nothing when raised; nothing when a blow is blocked (a block is not heard)')
    if st == 'parry':
        use.append('nothing when opened; `parry` (the clang) when the window closed within 0.25 s, that is when it met a blow')
    # hits
    dmg_any = any((v in ('melee_arc','projectile','area_effect') and (d.get('damage', {}) or {}).get('amount', 0) > 0) for _, v, d in steps(a))
    if any(v == 'projectile' for _, v, _ in steps(a)):
        hit.append('`impact` where the bolt vanished, if it met the world or vanished within 48 u of a body')
    if any(v == 'area_effect' for _, v, _ in steps(a)):
        harm = any(v == 'area_effect' and harmful(d) for _, v, d in steps(a))
        hit.append('`burst` at the area\'s first sample (its maker in sight)' if harm else 'nothing for the area (a helpful area is silent)')
    if any(v == 'projectile' and any('area' in t for t in d.get('on_hit', [])) for _, v, d in steps(a)):
        hit.append('`burst` for the impact area')
    if dmg_any:
        hit.append('`hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block')
    if st == 'parry':
        hit.append('the riposte: `hit` if the attacker\'s health is carried; `stagger` (the riposte staggers)')
    if not hit:
        hit.append('none (no damage)')
    return '; '.join(use), '; '.join(hit)

def telegraph_today(a):
    st = stance(a)
    if st == 'blow': return 'the wedge on the floor through the wind-up: true reach and arc, filling as the wind-up runs, in the side\'s colour (the own warm white, a friend blue, anybody else orange-red)'
    out = []
    for at, v, d in steps(a):
        if v == 'area_effect':
            k = list(d['shape'])[0]
            if d.get('delay_ms'): out.append(f"the disc lies on the floor from its placing for {d['delay_ms']} ms before it strikes (the burst plays at the placing, not at the strike)")
            elif k == 'cone': out.append('none before it lands; then a full disc of the cone\'s length, not its shape')
            else: out.append('none before it lands')
    if out: return '; '.join(out)
    if st == 'cast' and windup_s(a, 64) > 0: return 'none: the cast clip is the only sign before the release'
    return 'none'

def first_person_today(a, fps_holders):
    st = stance(a); fv = steps(a)[0][1]
    if a['slot'] == 'guard': return 'not in First Person: the style has no guard (MODES.md 3.7, `GunHasNoGuard`)'
    if a.get('creature'): return "a creature's: no player sees it in First Person but as a body in the world"
    base = ''
    if st == 'blow': base = 'the view model is drawn back to the right through the wind-up, cut across to the left on the swing, half back in the recovery; the slash band crosses the view under the eye; the wedge on the floor'
    elif fv == 'projectile' or any(v == 'projectile' for _, v, _ in steps(a)): base = 'the view model kicks at the release (back 3 u, up 14 deg, gone in about a sixth of a second); the own tracer leaves from the weapon\'s offset'
    elif fv == 'area_effect': base = 'nothing on the view model; the disc on the floor as in third person'
    elif st in ('dash', 'leap', 'blink'): base = 'nothing on the view model; the camera moves with the body'
    else: base = 'nothing on the view model or in the view'
    if not a.get('prop') and a['slot'] == 'primary': base += '; no prop, so no view model at all'
    return base

if __name__ == '__main__':
    for i, a in enumerate(AB):
        print(i, a['key'], stance(a), script_ms(a), clip_for(a, hold_of(a.get('prop'))))
