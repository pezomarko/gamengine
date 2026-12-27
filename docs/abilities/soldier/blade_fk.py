"""Where the Soldier's sword and shield are through every blow clip of his kit, posed on his own
skeleton exactly as the client poses him (fkbase.py: gm-model's sampling, skinning and grips), with
each clip stretched to each ability's own ticks at 64 Hz and 20 Hz (anim::clip_seconds). A6, team
Abilities, designer seat, 2026-12-24. Read-only on the repository.

    python3 -I blade_fk.py EXTRACT > blade_fk.txt

EXTRACT is a folder holding, from the abilities branch at the commit the report names,
`git archive skills/standard assets/built/content/avatars/striker.gmm assets/built/content/props
assets/content/anims assets/content/anims.toml assets/content/abilities.toml | tar -x -C EXTRACT`.

Points, in his feet frame (+X forward, +Y left, +Z up, units):
  TIP   the sword's tip, (31.2, 0, 0) in the prop's space (its built mesh: blade_fk.txt part 0)
  MID   the blade's middle, (18.8, 0, 0); BASE the blade's base above the guard, (6.5, 0, 0)
  GRIP  the fist, the prop's origin; SHIELD the shield's centre (0, 0, 2.1) and its face normal +Z
  FOOT_R the right foot's pivot (the Kick), FIST_R / FIST_L the prop_r / prop_l pivots (the Fists)
For each clip: its frames at 30 a second, with its marks; the tip's speed (units a second of the
clip's own time); its bearing about his vertical axis through the chest (0 straight ahead, + to
his left) and its height; then each ability's stance times mapped onto the clip.
"""
import math
import os
import sys
import tomllib

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fkbase import *  # noqa: E402,F401,F403

TIP, MID, BASE = (31.2, 0.0, 0.0), (18.8, 0.0, 0.0), (6.5, 0.0, 0.0)
SHIELD_C = (0.0, 0.0, 2.1)

# (ability, clip, windup_ms, active_ms, recovery_ms) from abilities.toml; the clip anims.toml plays
KIT = [
    ('sword', 'slash'), ('sword_2', 'cut'), ('sword_3', 'smash'), ('thrust', 'stab'),
    ('shield_bash', 'bash'), ('overhead', 'smash'), ('break_armor', 'slash'),
    ('fists', 'punch'), ('fists_2', 'punch'), ('kick', 'kick'), ('knife', 'jab'), ('drill', 'smash'),
]


def ticks(ms, hz):
    return -(-ms * hz // 1000)


def bearing(p, chest):
    dx, dy = p[0] - chest[0], p[1] - chest[1]
    return math.degrees(math.atan2(dy, dx))


def main():
    root = sys.argv[1]
    rows = load_root(root)
    abil = {r['key']: r for r in tomllib.load(open(os.path.join(root, 'assets/content/abilities.toml'), 'rb'))['ability']}
    m = gmm(os.path.join(root, 'assets/built/content/avatars/striker.gmm'))
    piv, mask = m['pivots'], m['mask']
    hips_z = piv[B['hips']][2]
    print('== 0. his model (assets/built/content/avatars/striker.gmm) and the props')
    print(f'frame {m["frame"]}, mask {mask:#x}, hips {hips_z:.2f}, head bone z {piv[B["head"]][2]:.2f}, neck {piv[B["neck"]][2]:.2f}, '
          f'chest {fmt(piv[B["chest"]])}')
    for n in ('upper_arm_r', 'forearm_r', 'hand_r', 'prop_r', 'upper_arm_l', 'hand_l', 'prop_l', 'thigh_r', 'foot_r', 'toe_r'):
        print(f'  {n:12s} {fmt(piv[B[n]])}')
    arm = math.dist(piv[B['upper_arm_r']], piv[B['prop_r']])
    print(f'  shoulder to prop_r {arm:.1f} u; shoulder off the centre line {abs(piv[B["upper_arm_r"]][1]):.1f} u')
    sw = gmm(os.path.join(root, 'assets/built/content/props/sword.gmm'))
    xs = [v[0][0] for v in sw['verts']]
    print(f'sword: {len(sw["verts"])} vertices, x {min(xs):.1f} (pommel) to {max(xs):.1f} (tip); the guard at x 3.8 to 6.1 (y +-3.0); '
          f'the blade x 6.1 to 31.2, 4.2 u wide at its base, 1.4 at its tip, its flat +-0.2 (the edge along the prop\'s Y)')
    for k, (ab, ck) in enumerate([('idle_blade', 'idle_blade')] + KIT):
        pass
    for ck in ['idle_blade', 'slash', 'cut', 'smash', 'stab', 'bash', 'shield_up', 'punch', 'kick', 'jab', 'hit', 'block']:
        row = rows[ck]
        c = clip(root, rows, ck)
        print(f'\n== {ck}: {len(c.frames)} frames at {c.fps}/s, {c.seconds():.2f} s, strike {c.strike}, rest {c.rest}; source {row.get("source")}')
        prev = None
        n = len(c.frames)
        step = max(1, c.fps // 30)
        for f in range(0, n, step):
            t = f / c.fps
            rot, off = c.sample(t, hips_z)
            sk = skin(piv, mask, rot, off)
            ar = attach_right(piv, sk)
            al = attach_left(piv, sk)
            tip, mid, base, grip = m_pt(ar, TIP), m_pt(ar, MID), m_pt(ar, BASE), m_pt(ar, (0, 0, 0))
            sc = m_pt(al, SHIELD_C)
            sn = m_dir(al, (0, 0, 1))
            chest = m_pt(sk[B['chest']], piv[B['chest']])
            foot = m_pt(sk[B['foot_r']], piv[B['foot_r']])
            fr = m_pt(sk[B['prop_r']], piv[B['prop_r']])
            fl = m_pt(sk[B['prop_l']], piv[B['prop_l']])
            head = m_pt(sk[B['head']], piv[B['head']])
            speed = 0.0 if prev is None else math.dist(tip, prev) / (step / c.fps)
            prev = tip
            mark = ''
            if c.strike is not None and abs(t - c.strike) < 0.5 / c.fps:
                mark += ' <- strike'
            if c.rest is not None and abs(t - c.rest) < 0.5 / c.fps:
                mark += ' <- rest'
            blade_el = math.degrees(math.asin(max(-1, min(1, (tip[2] - base[2]) / max(1e-6, math.dist(tip, base))))))
            print(f'  t {t:4.2f}: tip {fmt(tip)} b {bearing(tip, chest):6.1f} v {speed:5.0f} | mid {fmt(mid)} | grip {fmt(grip)} '
                  f'blade {blade_el:5.1f} deg | shield {fmt(sc)} n {fmt(sn, 4, 2)} | fist_r {fmt(fr)} fist_l {fmt(fl)} foot_r {fmt(foot)} head z {head[2]:4.1f}{mark}')
    print('\n== the abilities: each stance\'s span in the clip, and the clip\'s speed (x its own) at 64 Hz and 20 Hz')
    for ab, ck in KIT:
        a = abil[ab]
        arc = a['step'][0]['melee_arc']
        c = clip(root, rows, ck)
        for hz in (64, 20):
            w, ac, rc = (ticks(arc[k], hz) for k in ('windup_ms', 'active_ms', 'recovery_ms'))
            ws, as_, rs = w / hz, ac / hz, rc / hz
            s = c.strike or 0.0
            r = c.rest if c.rest is not None else c.seconds()
            end = c.seconds()
            rate = min(max((end - r) / rs, 1.0), RECOVER_MOST) if rs > 0 else 1.0
            shown = min(rs * rate, end - r)
            print(f'  {ab:12s} {hz:2d} Hz: wind-up {w:2d} t ({ws * 1000:5.1f} ms) plays [0, {s:.2f}) x{s / ws:4.2f}; '
                  f'swing {ac} t ({as_ * 1000:5.1f} ms) plays [{s:.2f}, {r:.2f}) x{(r - s) / as_:4.2f}; '
                  f'recovery {rc:2d} t ({rs * 1000:5.1f} ms) plays [{r:.2f}, {r + shown:.2f}) of {end:.2f} at x{rate:4.2f}'
                  f'{"  (its tail cut)" if r + shown < end - 1e-6 else ""}')


if __name__ == '__main__':
    main()
