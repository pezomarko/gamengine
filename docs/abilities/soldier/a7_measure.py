"""A7 (2026-12-24): his clips measured on his body as built (the committed .gmk files and rows).

    python3 -I a7_measure.py ROOT > a7_measure.txt

1. The anchors: for every ability, the tip (the boss, a fist) at the strike and the rest marks,
   and the blade's sweep through the row's arc (as sweep_check.py: bearing about his chest, 0
   ahead, + to his left; height; reach from his centre line), against SOLDIER-KIT.md's.
2. The stretch of each ability's clip at 64 Hz and 20 Hz (wind-up, active part; x1/3 to x3).
3. The head (the head bone: its lowest, the standing idle's 49.9) and the feet (the lowest foot
   or toe pivot, how far a foot slides) in every frame.
4. The joints in every frame: the elbows' bend (forward, or back if negative), the wrists' twist
   and bend, both arms.
5. The first drawn frame of each wind-up against the idle: the 0.07 s fade into WINDUP from the
   armed idle (anim.rs `fade_secs`), its first frame 1/60 s in: the tip, the shield's centre and
   the fists moved from where the idle has them, in units and in pixels at 10 m (2.2 px a unit)
   and at 30 m (0.73); the same at the second and third frames.
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import a7_arms  # noqa: E402
import a7_fk  # noqa: E402
import a7_plans  # noqa: E402
import a7_rows  # noqa: E402

F = a7_fk.F
B = a7_fk.B
KIT = [  # ability, clip, the idle it begins from, anchor, arc half-angle, reach, the kit's words
    ('sword', 'sword_cut', 'idle_blade', 'TIP', 45, 72, 'strike tip (-22, -30, 27); in at -45 at 14 u, +25 at 46 u, ends high 64'),
    ('sword_2', 'backcut', 'idle_blade', 'TIP', 55, 76, 'strike tip (-13, -13, 29); from his left 16 u, front 18 u, right 28-38 u'),
    ('sword_3', 'cut', 'idle_blade', 'TIP', 35, 80, 'in at -28 at 62 u, across 37 u, out +34 at 21 u, floor +63 at 9 u'),
    ('thrust', 'lunge', 'idle_blade', 'TIP', 15, 84, 'strike tip (36, -6, 43); out (52, -6, 43) at 0.27'),
    ('shield_bash', 'bash_drawn', 'idle_blade', 'SHIELD', 30, 60, 'cocked (-2, 14, 42) at 0.11; driven (16, -2, 40) at 0.20; rest (13, -8, 40)'),
    ('overhead', 'mighty', 'idle_blade', 'TIP', 30, 80, 'down the middle: 55 u at +16, 15 u at +5, resting 11 u'),
    ('illusion_slash', 'wave_cut', 'idle_blade', 'TIP', 45, 72, 'release where the blade crosses his front: 43 u out, bearing 0, 25 u'),
    ('break_armor', 'round_cut', 'idle_blade', 'TIP', 30, 80, 'in at -24 at 31 u, across 22 u, out +28 at 14 u'),
    ('fists', 'punch_drawn', 'idle', 'FIST_R', 30, 48, 'drawn back (2, -6, 46) at 0.12; strike (14, -7, 44)'),
    ('fists_2', 'hook', 'idle', 'FIST_R', 30, 48, 'strike (7, -17, 38); in to (44, 0, 22) at 0.27'),
]
OTHERS = ['shield_jolt', 'guard_broken', 'hit_heavy', 'fall', 'get_up', 'shot_kick', 'reload_musket']


def bearing(p, chest):
    return math.degrees(math.atan2(p[1] - chest[1], p[0] - chest[0]))


def pose(body, rot, off):
    return body.points(list(rot) + [(0, 0, 0, 1)] * 3, tuple(x * body.hips_z for x in off))


def main():
    root = sys.argv[1]
    body = a7_fk.Soldier(root)
    print('== 1. The anchors (his feet frame: +X forward, +Y left, +Z up, units)')
    for ability, key, idle, anchor, half, reach, kit in KIT:
        c = body.clip(key)
        print(f'\n{ability} ({key}): the kit: {kit}')
        for name, t in (('strike', c.strike), ('rest', c.rest)):
            if t is None:
                continue
            p = body.points(*body.pose_at(key, t))
            extra = f'; shield {a7_fk.fmt(p["SHIELD"])} n {a7_fk.fmt(p["SHIELD_N"], 5, 2)}' if anchor != 'SHIELD' else ''
            print(f'  {name:6s} {t:4.2f}: {anchor} {a7_fk.fmt(p[anchor])} bearing {bearing(p[anchor], p["chest"]):6.1f} '
                  f'height {p[anchor][2]:5.1f} out {math.hypot(p[anchor][0] - p["chest"][0], p[anchor][1] - p["chest"][1]):5.1f}{extra}')
        if anchor == 'TIP':
            lo = (c.strike or 0) - 0.07
            hi = (c.rest if c.rest is not None else (c.strike or 0) + 0.13) + 0.10
            inside = []
            for f in range(len(c.frames)):
                t = f / c.fps
                if t < lo or t > hi:
                    continue
                p = body.points(*body.pose_at(key, t))
                b = bearing(p['TIP'], p['chest'])
                out = math.hypot(p['TIP'][0] - p['chest'][0], p['TIP'][1] - p['chest'][1])
                if abs(b) <= half:
                    inside.append((t, b, p['TIP'][2], out))
                print(f'    {t:4.2f}: tip {a7_fk.fmt(p["TIP"])} bearing {b:6.1f} height {p["TIP"][2]:5.1f} out {out:5.1f}'
                      f'{"  in the arc" if abs(b) <= half else ""}')
            if inside:
                a, z = inside[0], inside[-1]
                way = 'to his left (right to left)' if z[1] > a[1] else 'to his right (left to right)'
                print(f'  in the arc from {a[0]:.2f} (bearing {a[1]:.0f}, height {a[2]:.0f}, out {a[3]:.0f}) to {z[0]:.2f} '
                      f'(bearing {z[1]:.0f}, height {z[2]:.0f}, out {z[3]:.0f}); it sweeps {way}')
    print('\n== 2. The stretch (x the clip\'s own speed; 1/3 to 3 allowed)')
    for ability, key, *_ in KIT:
        c = body.clip(key)
        for hz in (64, 20):
            w, a, r = a7_plans.times(ability, hz)
            s = c.strike or 0.0
            if ability in a7_plans.CASTS:
                print(f'  {ability:14s} {hz} Hz: cast {w * 1000:5.1f} ms plays [0, {s:.2f}) x{s / w:4.2f}')
                continue
            rr = c.rest if c.rest is not None else c.seconds()
            end = c.seconds()
            rate = min(max((end - rr) / r, 1.0), 2.0)
            print(f'  {ability:14s} {hz} Hz: wind-up {w * 1000:5.1f} ms x{s / w:4.2f}; active {a * 1000:5.1f} ms x{(rr - s) / a:4.2f}; '
                  f'recovery {r * 1000:5.1f} ms plays [{rr:.2f}, {min(end, rr + r * rate):.2f}) of {end:.2f} at x{rate:4.2f}')
    print('\n== 3. Head and feet in every frame')
    idle = body.points(*body.pose_at('idle_blade', 0.0))
    for key in [k[1] for k in KIT] + OTHERS:
        c = body.clip(key)
        heads, lows, slide = [], [], 0.0
        first = None
        for f in range(len(c.frames)):
            p = body.points(*c.sample(f / c.fps, body.hips_z))
            heads.append(p['head'][2])
            lows.append(min(p['foot_l'][2], p['foot_r'][2], p['toe_l'][2], p['toe_r'][2]))
            feet = (p['foot_l'], p['foot_r'])
            first = first or feet
            slide = max(slide, max(math.hypot(a[0] - b[0], a[1] - b[1]) for a, b in zip(feet, first)))
        print(f'  {key:13s} head lowest {min(heads):5.1f} (the idle\'s {idle["head"][2]:.1f}), highest {max(heads):5.1f}; '
              f'lowest foot/toe {min(lows):4.1f} to {max(lows):4.1f} over the floor; a foot moves {slide:4.1f} u at most')
    print('\n== 4. The joints in every frame (degrees)')
    for key in [k[1] for k in KIT] + OTHERS:
        c = body.clip(key)
        worst = {}
        for f in range(len(c.frames)):
            rot = c.frames[f][0]
            for side in 'lr':
                fore, hand = rot[B['forearm_' + side]], rot[B['hand_' + side]]
                tw_f, sw_f, swq = a7_arms.swing_twist(fore, (0.0, 1.0, 0.0))
                hinge = (0.0, 0.0, -1.0) if side == 'l' else (0.0, 0.0, 1.0)
                sa = math.sqrt(swq[0] ** 2 + swq[1] ** 2 + swq[2] ** 2) or 1.0
                along = (swq[0] * hinge[0] + swq[1] * hinge[1] + swq[2] * hinge[2]) / sa
                flex = sw_f * (1 if along >= 0 else -1)
                tw_h, sw_h, _ = a7_arms.swing_twist(hand, (0.0, 1.0, 0.0))
                w = worst.setdefault(side, [999, -999, 0, 0, 0])
                w[0], w[1] = min(w[0], flex), max(w[1], flex)
                w[2], w[3], w[4] = max(w[2], abs(tw_f)), max(w[3], abs(tw_h)), max(w[4], sw_h)
        print(f'  {key:13s} ' + '; '.join(f'{s} elbow {w[0]:5.0f} to {w[1]:4.0f}, forearm twist {w[2]:3.0f}, wrist twist {w[3]:3.0f} '
                                         f'bend {w[4]:3.0f}' for s, w in sorted(worst.items())))
    print('\n== 5. The first drawn frames of each wind-up against the idle (the 0.07 s fade from the armed idle)')
    for ability, key, idle_key, *_ in KIT:
        c = body.clip(key)
        w, _, _ = a7_plans.times(ability, 64)
        ir, io = body.pose_at(idle_key, 0.0)
        ip = body.points(ir, io)
        line = []
        for k in (1, 2, 3):
            t = k / 60
            s = a7_fk.stance_seconds(c, 'cast' if ability in a7_plans.CASTS else 'windup', t, (w, 0.0, 0.0) if ability in a7_plans.CASTS else a7_plans.times(ability, 64))
            cr, co = c.sample(s, body.hips_z)
            u = min(1.0, t / (0.12 if ability in a7_plans.CASTS else 0.07))
            e = u * u * (3 - 2 * u)
            rot = [a7_fk.F.qlerp(a, b, e) for a, b in zip(ir, cr)]
            off = tuple(a + (b - a) * e for a, b in zip(io, co))
            p = body.points(rot, off)
            moved = max(math.dist(p[n], ip[n]) for n in ('TIP', 'SHIELD', 'FIST_R', 'FIST_L'))
            line.append(f'frame {k}: {moved:4.1f} u = {moved * 2.2:4.1f} px at 10 m, {moved * 0.73:4.1f} at 30 m')
        print(f'  {ability:14s} ' + '; '.join(line))


if __name__ == '__main__':
    main()
