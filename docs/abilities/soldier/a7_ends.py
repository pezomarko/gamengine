"""A7 (2026-12-24): how a blow's clip meets the idle. After the recovery's last tick the client fades
0.12 s from the pose the recovery reached (its clip time `rest + R x rate`, the rate the clip's tail
over the recovery, at most twice its speed) to the armed idle: what moves in that fade, in units
and in units a second, at 64 Hz and 20 Hz; and where the clip itself stands (the head, the tip) at
its own end. Read-only.

    python3 -I a7_ends.py ROOT CLIP:ABILITY [...]
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import a7_fk  # noqa: E402
import a7_plans  # noqa: E402


def main():
    root = sys.argv[1]
    body = a7_fk.Soldier(root)
    idle = body.points(*body.pose_at('idle_blade', 0.0))
    print(f'the armed idle: head z {idle["head"][2]:.1f}, tip {a7_fk.fmt(idle["TIP"])}, shield {a7_fk.fmt(idle["SHIELD"])}')
    for arg in sys.argv[2:]:
        key, ability = arg.split(':')
        clip = body.clip(key)
        end = clip.seconds()
        for hz in (64, 20):
            act = a7_plans.times(ability, hz)
            if ability in a7_plans.CASTS:
                s = clip.strike
                label = 'release'
            else:
                s = a7_fk.stance_seconds(clip, 'recover', act[2], act)
                label = 'recovery end'
            p = body.points(*body.pose_at(key, s))
            dh = idle['head'][2] - p['head'][2]
            dt = math.dist(idle['TIP'], p['TIP'])
            ds = math.dist(idle['SHIELD'], p['SHIELD'])
            print(f'{key:12s} {ability:14s} {hz} Hz: {label} at clip {s:4.2f} of {end:4.2f}: head {dh:5.1f} u under the idle\'s, '
                  f'tip {dt:5.1f} u and shield {ds:5.1f} u from the idle\'s: over the 0.12 s fade {dh / 0.12:4.0f}, '
                  f'{dt / 0.12:4.0f}, {ds / 0.12:4.0f} u/s')
        e = body.points(*body.pose_at(key, end))
        print(f'{"":12s} {"":14s} the clip\'s own end: head {idle["head"][2] - e["head"][2]:5.1f} u under, tip '
              f'{math.dist(idle["TIP"], e["TIP"]):5.1f} u, shield {math.dist(idle["SHIELD"], e["SHIELD"]):5.1f} u from the idle\'s')


if __name__ == '__main__':
    main()
