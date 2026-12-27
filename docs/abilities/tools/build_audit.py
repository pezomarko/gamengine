"""Builds audit.toml: one table per ability of assets/content/abilities.toml, its holders, verbs
and timing, today's clip, effect, sounds, telegraph, status visual and First Person (derived from
the tables and the client rules read at main 01c8fb99), and the targets (targets.py)."""
import sys, os, json
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from gamedata import *
from today import (ticks, steps, stance, script_ms, clip_for, describe_steps, effect_today, cues_today,
                   telegraph_today, statuses_applied, status_today, first_person_today, windup_s, harmful)
from holders import holders, weapons
from targets import T

H = holders()
# the bare hands' chain: fists -> fists_2 (the kit takes a chain's stages with any primary)
for h in list(H[KEY['fists']]):
    H[KEY['fists_2']].append(dict(h, cell='chain stage of the bare hands', right=None, left=h.get('left') if h.get('kind') == 'body' else None))

SHOOTER_PROPS = {'crossbow', 'musket', 'pistol', 'staff', 'bow', 'wand'}  # weapons whose primaries shoot

def fmt_ms(ms):
    return f"{ms} ms ({ticks(ms, 64)}/{ticks(ms, 20)} t)"

def timing(a):
    st = stance(a); parts = []
    s = steps(a)
    if a['slot'] == 'guard':
        g = a['step'][0]['guard']
        if 'block' in g: parts.append('held while the guard key is down')
        else:
            p = g['parry']
            parts.append(f"window {fmt_ms(p['window_ms'])}; a whiff locks {fmt_ms(p['whiff_recovery_ms'])}")
    else:
        at, v, d = s[0]
        if v == 'melee_arc':
            if at: parts.append(f"starts at {fmt_ms(at)}")
            parts.append(f"wind-up {fmt_ms(d['windup_ms'])}, active {fmt_ms(d['active_ms'])}, recovery {fmt_ms(d['recovery_ms'])}")
        elif v == 'move_self':
            k = [x for x in d if x not in ('iframes_ms', 'cancel')][0]
            dur = d[k].get('duration_ms')
            parts.append(f"{k} {fmt_ms(dur)}" if dur else f"{k}, at once")
            if d.get('iframes_ms'): parts.append(f"untouchable {fmt_ms(d['iframes_ms'])}")
        else:
            parts.append(f"cast {fmt_ms(at)} to the release" if at else 'at once (no wind-up)')
        for at2, v2, d2 in s[1:]:
            if v2 == 'melee_arc':
                parts.append(f"then at {fmt_ms(at2)} an arc: wind-up {fmt_ms(d2['windup_ms'])}, active {fmt_ms(d2['active_ms'])}")
            elif v2 in ('apply_status',):
                parts.append(f"{d2['status']} at {fmt_ms(at2)}" if at2 else f"{d2['status']} at once")
            elif v2 == 'area_effect':
                parts.append(f"an area at {fmt_ms(at2)}")
        for at2, v2, d2 in s:
            if v2 == 'area_effect':
                if d2.get('delay_ms'): parts.append(f"the area strikes {fmt_ms(d2['delay_ms'])} after its placing")
                if d2.get('duration_ms'): parts.append(f"the area lasts {fmt_ms(d2['duration_ms'])}, a pulse every {fmt_ms(d2['interval_ms'])}")
        sm = script_ms(a)
        parts.append(f"script {fmt_ms(sm) if sm else 'one tick'}" + (' (it ends at the release: no recovery on the server)' if st == 'cast' and sm else ''))
    if 'firearm' in a:
        f = a['firearm']; parts.append(f"cycle {fmt_ms(f['cycle_ms'])} (its cooldown), reload {fmt_ms(f['reload_ms'])}, magazine {f['magazine']}")
    if a.get('cooldown_ms'): parts.append(f"cooldown {fmt_ms(a['cooldown_ms'])}")
    cost = []
    if a.get('stamina'): cost.append(f"{a['stamina']} ST")
    if a.get('focus'): cost.append(f"{a['focus']} MP")
    if a.get('stamina_share'): cost.append(f"{a['stamina_share'] // 10}% of ST")
    if a.get('focus_share'): cost.append(f"{a['focus_share'] // 10}% of MP")
    if cost: parts.append('costs ' + ', '.join(cost))
    if a.get('move_scale') is not None and a['slot'] != 'guard': parts.append(f"moves at {a['move_scale']}x while it runs")
    return '; '.join(parts)

def who(i, a):
    hs = H[i]; out = []
    bodies = [h for h in hs if h['kind'] == 'body' and h['mode'] == 'action']
    if bodies:
        def hands(h):
            if 'bare hands' in h['cell']: return 'empty hands'
            return (h['right'] or 'empty hands') + (' + ' + h['left'] if h.get('left') else '')
        out.append('Bodies (starter hands, Action and Classic): ' + '; '.join(sorted({f"{h['who']}: {h['cell']} ({hands(h)})" for h in bodies})))
    fps = [h for h in hs if h['kind'] == 'body' and h['mode'] == 'fps']
    if fps:
        cells = {}
        for h in fps: cells.setdefault(f"{h['cell']} ({'empty hands' if 'bare hands' in h['cell'] else (h['right'] or 'empty hands')})", []).append(h['who'])
        out.append('First Person: ' + '; '.join(f"{', '.join(sorted(set(v)))}: {k}" for k, v in sorted(cells.items())))
    ws = weapons(a)
    if ws:
        names = {'prop': 'blow of', 'secondary_of': 'second move of', 'spell_of': 'Weapon skill of', 'essence_of': 'Signature of'}
        by = {}
        for f, m in ws: by.setdefault(names[f], []).append(m)
        txt = '; '.join(f"the {k} {', '.join(v)}" for k, v in by.items())
        if a.get('aspect'): txt += f" (a body of {a['aspect'].title()})"
        out.append('Weapons: ' + txt)
    if a['key'] == 'shield_bash': out.append('Left hand: the second move of a shield, buckler or tower shield (over the weapon\'s own)')
    if a['key'] == 'shield_wall': out.append('Left hand: the guard of a shield, buckler or tower shield')
    if a['key'] == 'brace': out.append('Left hand: the guard of a focus')
    if a['key'] == 'mend': out.append('Left hand: the second move of a focus (over the weapon\'s own)')
    if a['key'] == 'pistol': out.append('Left hand: the second move of a pistol (First Person only)')
    if a['key'] == 'kick': out.append('Everyone: the bare hands\' second move, so the second move of every weapon without one of its own')
    if a['key'] == 'parry': out.append('Everyone: the bare hands\' guard, so the guard of anybody with nothing in the left hand (not in First Person)')
    if a['key'] == 'knife': out.append('Everyone in First Person: the knife on key 3')
    pre = [h for h in hs if h['kind'] == 'preset']
    if pre: out.append('Presets (bots, the arena, the lent squad): ' + ', '.join(sorted({f"{h['who']} ({h['cell']})" for h in pre})))
    cre = [h for h in hs if h['kind'] == 'creature']
    if cre:
        def where(h):
            if h.get('npc'): return 'stands in the town, never fights'
            if h.get('still'): return 'stands still in the town, never acts'
            return {'dungeon': 'posted in the dungeon', 'town': 'posted in the town'}.get(h.get('posted'), 'posted in no map')
        out.append('Creatures: ' + ', '.join(sorted({f"{h['who']} ({h['cell']}; {where(h)})" for h in cre})))
    if not out: out.append('nobody')
    return out

def status_of(i, a):
    if a.get('retired'): return 'retired'
    if a.get('creature'): return 'creature only'
    hs = H[i]
    if any(h['kind'] == 'body' for h in hs): return 'in a starter kit'
    if weapons(a) or a['key'] in ('mend', 'pistol'): return 'by weapon (in no starter kit)'
    if any(h['kind'] == 'preset' for h in hs): return 'presets only'
    if a['key'].endswith('_blow'): return 'by element choice (the empty hands of a magic body of that element)'
    return 'nobody'

def holds_for(i, a):
    pairs = set()
    for h in H[i]:
        if h.get('still') or h.get('npc'): continue   # the dummy and the smith never act
        pairs.add((h['hold'], h.get('off', 'empty')))
    for f, m in weapons(a):
        if f == 'prop': pairs.add((hold_of(m), 'empty'))
        else: pairs.add((hold_of(m), 'empty'))
    if not pairs: pairs.add((hold_of(a.get('prop')), 'empty'))
    return sorted(pairs)

def clip_today(i, a):
    st = stance(a); res = {}
    for hold, off in holds_for(i, a):
        c = clip_for(a, hold, off if st in ('guard', 'parry') else 'empty')
        label = f"{hold}" + (f" + left {off}" if st in ('guard', 'parry') and off != 'empty' else '')
        res.setdefault(c, []).append(label)
    if len(res) == 1:
        c, ls = next(iter(res.items()))
        return c + f" (holding: {', '.join(sorted(set(ls)))})"
    return '; '.join(f"{', '.join(sorted(set(ls)))}: {c}" for c, ls in res.items())

def fp_available(i, a):
    if a.get('retired'): return False, 'retired'
    if a.get('creature'): return False, "a creature's ability: no player holds it"
    if a['slot'] == 'guard': return False, 'First Person has no guard (MODES.md 3.7)'
    key = a['key']
    if a['slot'] == 'primary':
        if holds_in('fps', a):
            return True, ('held: it shoots' if shoots(a) else 'held: a body\'s own melee (`gun_melee`)')
        return False, 'a melee weapon\'s blow: the style\'s hands take only what shoots (GEAR.md 5.1)'
    if a['slot'] == 'extra':
        if key == 'knife': return True, 'the knife on key 3'
        root = next((r for r in AB if r.get('chain', {}).get('next') == key or (r.get('chain') and AB[KEY[r['chain']['next']]].get('chain', {}).get('next') == key)), None)
        if root and holds_in('fps', root): return True, f"a stage of the chain of {root['key']}, which the style holds"
        return False, 'a stage of a melee weapon\'s chain'
    if a['slot'] == 'secondary':
        if key == 'kick': return True, 'the bare hands\' second move, which the style keeps when its weapon brings none'
        if key in ('pistol', 'mend'): return True, 'a left-hand second move that shoots'
        if key == 'shield_bash': return False, 'the shield\'s second move does not shoot, so the style does not take it'
        if shoots(a) and any(m in SHOOTER_PROPS for f, m in weapons(a)): return True, 'the second move of a weapon the style holds, and it shoots'
        return False, 'a second move that does not shoot (or of a weapon the style does not hold)'
    if a['slot'] == 'active':
        if any(b['skill'] == key for b in BODIES): return True, 'a body skill: the body\'s in every style'
        if a.get('spell_of'):
            if shoots(a) and any(m in SHOOTER_PROPS for m in a['spell_of']): return True, 'the Weapon skill of a weapon the style holds, and it shoots'
            return False, 'a Weapon skill the style does not take (it does not shoot, or its weapon is not held there)'
        if a.get('essence_of'):
            if any(m in SHOOTER_PROPS for m in a['essence_of']): return True, 'the Signature of a weapon the style holds (a Signature is not filtered by the style: `essence_of` in worn.rs)'
            return False, 'the Signature of a weapon the style does not hold'
        return False, 'held by presets only (none in First Person) ' if not any(h.get('mode') == 'fps' for h in H[i]) else (True, 'a preset\'s')
    return False, '?'

def today_status(a):
    sts = statuses_applied(a)
    if not sts: return 'none (it applies no status)'
    names = WORDS['status']
    on = {'actor': 'the caster', 'attacker': 'the attacker', 'allies': 'the allies it catches', 'area': 'the bodies it catches', 'hit': 'the body hit'}
    return '; '.join(f"{names.get(s, {}).get('name', s)} ({s}) on {on.get(tg, 'the body hit')}: {status_today(s)}" for s, tg in sts)


def short(i, a, row):
    st = stance(a); s = steps(a)
    # who
    hs = H[i]
    bodies = sorted({h['who'] + ' ' + h['cell'].replace('chain stage of the bare hands', 'Hook').replace('chain stage', 'chain') for h in hs if h['kind'] == 'body' and h['mode'] == 'action'})
    cre = sorted({h['who'] for h in hs if h['kind'] == 'creature' and not h.get('still') and not h.get('npc') and h.get('posted')})
    pre = sorted({h['who'] for h in hs if h['kind'] == 'preset'})
    if bodies: w = ', '.join(bodies[:3]) + (' +' + str(len(bodies) - 3) if len(bodies) > 3 else '')
    elif weapons(a): w = ', '.join(sorted({m for f, m in weapons(a)}))[:40] + (' (' + a['aspect'] + ')' if a.get('aspect') else '')
    elif a['key'].endswith('_blow'): w = 'empty hands, ' + (a.get('aspect') or 'no element')
    else: w = ''
    if cre: w += ('; ' if w else '') + ', '.join(cre)
    fpb = sorted({h['who'] for h in hs if h['kind'] == 'body' and h['mode'] == 'fps'})
    if not bodies and fpb:
        w = ('First Person: ' + (', '.join(fpb) if len(fpb) < 8 else 'everyone')) + ('; ' + w if w else '')
    lent = sorted({h['who'] for h in hs if h['kind'] == 'preset' and h['who'] in ('ironclad', 'mender', 'frostweaver')})
    if lent: w += ('; ' if w else '') + 'lent ' + ', '.join(lent)
    if not w and pre: w = 'presets: ' + ', '.join(pre)
    if a.get('retired'): w = 'retired'
    # verbs
    vs = []
    for at, v, d in s:
        if v == 'melee_arc': vs.append(f"arc {d['reach']}x{d['arc']}")
        elif v == 'projectile': vs.append('bolt' + (f" x{d['count']}" if d.get('count', 1) > 1 else ''))
        elif v == 'area_effect':
            k = list(d['shape'])[0]; sh = d['shape'][k]
            vs.append('cone ' + str(sh['length']) if k == 'cone' else f"{'ring' if (isinstance(d['origin'], str) and d['origin'] == 'self_feet') else 'area'} {sh.get('radius')}" + (' lasting' if d.get('duration_ms') else ''))
        elif v == 'apply_status': vs.append(d['status'])
        elif v == 'move_self': vs.append([x for x in d if x not in ('iframes_ms', 'cancel')][0])
        elif v == 'guard': vs.append('block' if 'block' in d else 'parry')
    verbs = ', '.join(dict.fromkeys(vs))
    # timing
    if a['slot'] == 'guard': tm = 'held' if 'block' in a['step'][0]['guard'] else 'window 150'
    else:
        at, v, d = s[0]
        if v == 'melee_arc': tm = f"{d['windup_ms']}/{d['active_ms']}/{d['recovery_ms']}"
        elif v == 'move_self':
            k = [x for x in d if x not in ('iframes_ms', 'cancel')][0]; tm = f"{k} {d[k]['duration_ms']}" if d[k].get('duration_ms') else f"{k}, at once"
        else: tm = f"cast {at}" if at else 'at once'
    if a.get('cooldown_ms'): tm += f", cd {a['cooldown_ms']}"
    # clip
    import re
    clips = list(dict.fromkeys(re.findall(r'`([a-z_]+)`', row['today']['clip'].replace('on the `idle` legs', ''))))
    clip = ', '.join(clips) if clips else ''
    if 'procedural' in row['today']['clip']: clip = (clip + ', ' if clip else '') + 'procedural'
    if 'one tick' in row['today']['clip']: clip += ' (1 tick)'
    # effect
    if st == 'blow': eff = 'wedge + slash'
    elif any(v == 'projectile' for _, v, _ in s): eff = 'tracer (own colour, others amber)' + (' + impact disc' if any(v == 'projectile' and any('area' in t for t in d.get('on_hit', [])) for _, v, d in s) else '')
    elif any(v == 'area_effect' for _, v, _ in s):
        d = next(d for _, v, d in s if v == 'area_effect')
        eff = ('full disc for a cone' if 'cone' in d['shape'] else 'disc') + (' orange' if harmful(d) else ' green')
    elif a['slot'] == 'guard': eff = 'none'
    else: eff = 'none'
    # sound
    if st == 'blow': snd = 'swing (own: at wind-up start)'
    elif st == 'cast' and any(v in ('projectile', 'area_effect') for _, v, _ in s):
        snd = 'cast' + (' + launch / impact' if any(v == 'projectile' for _, v, _ in s) else '') + (' + burst' if any(v == 'area_effect' and harmful(d) for _, v, d in s) else '')
    elif st == 'parry': snd = 'parry clang on success'
    elif st == 'dash': snd = 'dash (others only)'
    elif st == 'leap': snd = 'land'
    else: snd = 'none for its user'
    # telegraph
    if st == 'blow': tel = 'wedge'
    elif any(v == 'area_effect' and d.get('delay_ms') for _, v, d in s): tel = 'disc through the delay'
    else: tel = 'none'
    # status
    sts = statuses_applied(a)
    seen = {'stagger', 'root', 'taunt', 'haste', 'knockdown', 'launched'}
    stt = ', '.join(f"{x}{'' if x in seen else ' (unseen)'}" for x, _ in sts) if sts else '-'
    fp = 'yes' if fp_available(i, a)[0] else 'no'
    return dict(who=w, verbs=verbs, timing=tm, clip=clip, effect=eff, sound=snd, telegraph=tel, status=stt, first_person=fp)

def tq(s):
    return json.dumps(s, ensure_ascii=False)

def main(out):
    lines = ['# audit.toml: every ability of assets/content/abilities.toml (97 rows, file order = the row',
             '# index stored builds use), as it is today and as it should be. Draft A2 of team Abilities,',
             '# 2026-12-24, read against main 01c8fb99; made by tools/build_audit.py; AUDIT.md is made from it.',
             '# Ticks are given as (64 Hz / 20 Hz): combat zones run at 64, the play stack\'s town at 20',
             '# (scripts/dev/play.sh --hz 20); ms are rounded up to ticks (TickRate::ms_to_ticks).',
             '# Words: IDENTITY.md (colours, shapes, timbres, patches, status marks).', '']
    stats = []
    for i, a in enumerate(AB):
        tg = T[a['key']]
        avail, why = fp_available(i, a)
        cu, ch = cues_today(a)
        if stance(a) == 'dash' and any(v == 'melee_arc' for _, v, _ in steps(a)):
            cu += "; another's: `cast` when DASH turns to CAST for the last 4 ticks (if a snapshot holds it)"
        fp_today = first_person_today(a, None)
        if not avail:
            fp_today = f"not in First Person: {why}"
            fp_target = f"by design, none: {why}"
        else:
            fp_today = f"in First Person ({why}): {fp_today}"
            fp_target = tg['first_person']
            if a['key'] in ('overhead', 'kick', 'charge'):
                fp_target += '; in First Person the view model is the musket in hand, so the swing moves the musket: show the blow as a view nudge instead'
        row = {
            'row': i, 'key': a['key'], 'name': NAME.get(a['key'], a.get('name')), 'state': status_of(i, a),
            'slot': a['slot'], 'element': a.get('aspect', ''),
            'who': who(i, a), 'verbs': describe_steps(a), 'timing': timing(a), 'stance': stance(a),
            'today': {
                'clip': clip_today(i, a), 'effect': effect_today(a), 'sound_use': cu, 'sound_hit': ch,
                'telegraph': telegraph_today(a), 'status_visual': today_status(a), 'first_person': fp_today,
            },
            'target': {
                'clip': tg['clip'], 'effect': tg['effect'], 'sound_use': tg['sound_use'], 'sound_hit': tg['sound_hit'],
                'telegraph': tg['telegraph'], 'status_visual': tg['status'], 'first_person': fp_target,
            },
            'notes': tg.get('notes', ''),
        }
        stats.append(row)
        lines.append('[[ability]]')
        for k in ('row', 'key', 'name', 'state', 'slot', 'element', 'stance', 'timing'):
            v = row[k]
            lines.append(f"{k} = {v if isinstance(v, int) else tq(v)}")
        lines.append(f"who = {tq(row['who'])}")
        lines.append(f"verbs = {tq(row['verbs'])}")
        if row['notes']: lines.append(f"notes = {tq(row['notes'])}")
        row['short'] = short(i, a, row)
        for part in ('short', 'today', 'target'):
            lines.append(f'[ability.{part}]')
            for k, v in row[part].items():
                lines.append(f"{k} = {tq(v)}")
        lines.append('')
    open(out, 'w').write('\n'.join(lines))
    return stats


# ---------- the closing order (KITS.md) ----------
ORDER = [
    ('1. Sorceress (staff, Fire): the first proof', ['firebolt', 'flame_burst', 'parry', 'haste', 'fireball', 'seal_of_silence', 'fire_blow', 'kick', 'knife']),
    ('2. Soldier (sword and shield)', ['sword', 'sword_2', 'sword_3', 'shield_bash', 'shield_wall', 'overhead', 'illusion_slash', 'break_armor', 'thrust', 'fists', 'fists_2', 'musket', 'carbine']),
    ('3. Elder (wand and focus, Grass)', ['wand', 'mend', 'brace', 'purify', 'briar', 'sanctuary', 'grass_blow', 'dispel']),
    ('4. Thief (dagger, Air)', ['dagger', 'dagger_2', 'dagger_3', 'throwing_knife', 'slip', 'vanish', 'shadow_slash', 'knife_hands']),
    ('5. Brute (greataxe)', ['greataxe', 'charge', 'tiger_roar', 'primal_rage']),
    ('6. Huntress (bow, Air)', ['bow', 'volley', 'leap', 'poison_cloud', 'arrow_rain']),
    ('7. Veteran (crossbow)', ['crossbow', 'bellow', 'deadeye', 'venom_bolt']),
    ('8. Whelp (spear)', ['spear', 'dash', 'war_standard', 'tail_wind']),
    ('9. The staff\'s other elements (staff and wand)', ['ice_shard', 'chill_wave', 'frost_nova', 'water_blow', 'stone_throw', 'stomp', 'fortify', 'ground_blow',
                                                         'shadow_dart', 'gust', 'blink', 'air_blow', 'spark', 'static', 'thunderclap', 'electric_blow',
                                                         'thorn', 'briar_burst', 'staff', 'staff_sweep', 'force_blow']),
    ('10. The creatures and the lent squad (what the journey shows)', ['maul', 'quake', 'venom_thorn', 'drill', 'mace', 'greatsword']),
    ('11. The other weapons (worn by choice, in no starter kit)', ['hammer', 'hammer_sweep', 'slam', 'entangle', 'earthshaker', 'warhammer', 'axe', 'katana', 'pommel',
                                                                    'claymore', 'scythe', 'whirlwind', 'will_of_steel', 'pistol', 'backstab']),
]
_seen = [k for _, ks in ORDER for k in ks]
assert len(_seen) == len(set(_seen)) == len(AB), (len(_seen), len(set(_seen)), set(a['key'] for a in AB) - set(_seen))
GROUP = {k: (gi, g, ki) for gi, (g, ks) in enumerate(ORDER) for ki, k in enumerate(ks)}

def summary():
    st = {}
    own_rows = sorted({p['ability'] for p in PLAYS_ALL if 'ability' in p})
    clip_users = {}
    for p in PLAYS_ALL:
        if 'ability' in p: clip_users.setdefault(p['clip'], set()).add(p['ability'])
    hold_default = {p['clip'] for p in PLAYS_ALL if 'ability' not in p and 'model' not in p}
    unique = [k for k in own_rows if len(clip_users[[p['clip'] for p in PLAYS_ALL if p.get('ability') == k][0]]) == 1
              and [p['clip'] for p in PLAYS_ALL if p.get('ability') == k][0] not in hold_default]
    stances = {}
    for a in AB: stances[stance(a)] = stances.get(stance(a), 0) + 1
    one_tick = [a['key'] for a in AB if stance(a) in ('cast', 'leap', 'blink') and script_ms(a) == 0]
    casts_with_windup = [a['key'] for a in AB if stance(a) == 'cast' and script_ms(a) > 0
                         and not any(v == 'area_effect' and d.get('delay_ms') for _, v, d in steps(a))]
    cones = [a['key'] for a in AB for _, v, d in steps(a) if v == 'area_effect' and 'cone' in d['shape']]
    areas = [a['key'] for a in AB if any(v == 'area_effect' for _, v, _ in steps(a))]
    bolts = [a['key'] for a in AB if any(v == 'projectile' for _, v, _ in steps(a))]
    blows = [a['key'] for a in AB if stance(a) == 'blow']
    silent_own = [a['key'] for a in AB if (stance(a) == 'cast' and not any(v in ('projectile', 'area_effect') for _, v, _ in steps(a)))
                  or (stance(a) in ('dash', 'blink') and not any(v == 'melee_arc' for _, v, _ in steps(a)))
                  or a['slot'] == 'guard' and stance(a) == 'guard']
    states = {}
    for i, a in enumerate(AB): states[status_of(i, a)] = states.get(status_of(i, a), 0) + 1
    fp = sum(1 for i, a in enumerate(AB) if fp_available(i, a)[0])
    return {
        'rows': len(AB), 'retired': [a['key'] for a in AB if a.get('retired')],
        'by_state': states,
        'stances': stances,
        'clip_own_rows': own_rows, 'clip_own_rows_count': len(own_rows),
        'clip_played_by_no_other_ability': unique,
        'one_tick_casts_no_motion': one_tick,
        'casts_with_no_world_sign_before_release': casts_with_windup,
        'effects_of_their_own': 0,
        'blows_wedge_and_slash': len(blows), 'bolts_tracer': len(bolts), 'areas_disc': len(areas), 'cones_drawn_as_discs': cones,
        'sounds_of_their_own': 0, 'rows_setting_sound_key': sum(1 for a in AB if a.get('sound')),
        'silent_for_their_own_user_when_used': silent_own,
        'in_first_person_kits_possible': fp,
        'statuses_visible_on_a_body_today': ['stagger', 'root', 'taunt', 'haste', 'knockdown', 'launched'],
        'statuses_never_on_the_wire': ['cleanse', 'dispel'],
    }

PLAYS_ALL = ANIMS['play']
_main_orig = main
def main(out):
    rows = _main_orig(out + '.tmp')
    import tomllib
    body = open(out + '.tmp').read()
    os.remove(out + '.tmp')
    head, rest = body.split('[[ability]]', 1)
    sm = summary()
    lines = [head.rstrip('\n'), '', '[summary]']
    for k, v in sm.items():
        lines.append(f"{k} = {json.dumps(v, ensure_ascii=False)}" if not isinstance(v, dict) else f"{k} = {{ " + ', '.join(f'{json.dumps(a)} = {b}' for a, b in v.items()) + ' }')
    lines.append('')
    # add the group fields to each ability table
    out_rows = []
    for chunk in ('[[ability]]' + rest).split('[[ability]]\n')[1:]:
        key = next(l for l in chunk.splitlines() if l.startswith('key = ')).split(' = ', 1)[1].strip('"')
        gi, g, ki = GROUP[key]
        chunk = chunk.replace('\nstate = ', f"\ngroup = {json.dumps(g)}\norder = {gi * 100 + ki}\nstate = ", 1)
        out_rows.append('[[ability]]\n' + chunk)
    open(out, 'w').write('\n'.join(lines) + '\n' + ''.join(out_rows))
    return rows

if __name__ == '__main__' and len(sys.argv) > 2 and sys.argv[2] == '--again':
    pass

if __name__ == '__main__':
    stats = main(sys.argv[1])
    import tomllib
    back = tomllib.load(open(sys.argv[1], 'rb'))
    print(len(back['ability']), 'rows written and read back'); print(back['summary'])
