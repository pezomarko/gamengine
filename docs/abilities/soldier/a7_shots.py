"""A7 (2026-12-24): the Soldier's clips in the game's own renderer: one headless offline run of the
worktree's release gm-client a moment (no window, no sound: `headless::run` opens no mixer). A5's
a5_shots.py with his body, his props and a scratch assets root (a7_farm.py), so that a bundle that
is not the committed one (the clips being tuned; a clip without a row of its own played through a
stance the crowd can show) is the one drawn. Writes pictures under the folder given, nothing in
the repository.

How a moment is placed (gm-client `headless.rs`, `avatars.rs` `push_crowd`, `shown`,
`place_crowd`): the crowd's clock is `N/60 - 1` after N counted frames and the animator's runs
one frame ahead of it, so a stance `t` seconds old (t a multiple of 1/60) is drawn at
N = 60 t + 59. The camera is the offline eye at `--start` (46 u over its floor, level: headless
cannot pitch), and its yaw sways by 22 sin(0.7 N / 60) degrees with a crowd on screen, so the
start's yaw is given less that much. One member alone (`--crowd-only 0`) stands 160 u ahead of
`--crowd-at` and 24 u to its right, turned 180 from facing it (`--crowd-turn 180`): he faces the
crowd-at yaw. He wears his own model (`--crowd-dir` holding the bundle's striker.gmm alone).

    python3 -I a7_shots.py SCRATCHROOT CLIENT OUTDIR PLAN.json
"""
import json
import math
import os
import subprocess
import sys
import time

DT = 1.0 / 60.0
W, H = 1920, 1080
FOCAL = (H / 2) / math.tan(math.radians(37.5))
WORK = 'cache/art-work/A7'
FALL = 36 * 800.0 / 64 ** 2      # the offline eye's settle: 8 ticks of Quake gravity from rest (7.03 u)


def sway(n):
    return 22.0 * math.sin(0.7 * n * DT)


def frames_for(t_anim):
    return int(round(60.0 * t_anim + 59.0))


def crowd_at(subject, facing):
    s, c = math.sin(math.radians(facing)), math.cos(math.radians(facing))
    fwd, right = (c, s), (s, -c)
    return (subject[0] - fwd[0] * 160 - right[0] * 24, subject[1] - fwd[1] * 160 - right[1] * 24)


def project(eye, yaw, p):
    s, c = math.sin(math.radians(yaw)), math.cos(math.radians(yaw))
    f, r = (c, s, 0.0), (s, -c, 0.0)
    d = tuple(a - b for a, b in zip(p, eye))
    depth = sum(a * b for a, b in zip(d, f))
    if depth <= 1e-3:
        return None
    x = sum(a * b for a, b in zip(d, r)) / depth
    y = d[2] / depth
    return (W / 2 + x * FOCAL, H / 2 - y * FOCAL, depth)


def to_world(feet, yaw, p):
    s, c = math.sin(math.radians(yaw)), math.cos(math.radians(yaw))
    return (feet[0] + c * p[0] - s * p[1], feet[1] + s * p[0] + c * p[1], feet[2] + p[2])


def start_z(floor, eye):
    if abs(eye - 46.0) < 1e-6:
        return floor + 24.5
    assert eye > 48.0, 'an eye in the air must stay clear of the floor'
    return floor + eye - 22.0 + FALL


def run(scratch, client, out_png, cam, subject, facing, t_anim, act=None, prop='sword', off='shield', state='blow',
        extra=(), map_name='arena'):
    n = frames_for(t_anim)
    px, py = crowd_at(subject, facing)
    eye = cam[4] if len(cam) > 4 else 46.0
    cmd = [client, '--offline', '--headless', '--size', f'{W}x{H}', '--bench', str(n),
           '--map', os.path.join(scratch, f'assets/maps/built/{map_name}.bsp'),
           '--start', f'{cam[0]:.3f},{cam[1]:.3f},{start_z(cam[2], eye):.4f},{cam[3] - sway(n):.4f}',
           '--crowd', '1', '--crowd-only', '0', '--crowd-turn', '180',
           '--crowd-at', f'{px:.3f},{py:.3f},{subject[2]:.3f},{facing:.4f}',
           '--crowd-dir', os.path.join(WORK, 'crowd-soldier'), '--cache-dir', os.path.join(WORK, 'model-cache'),
           '--crowd-state', f'{state},0', '--screenshot', out_png[:-4] + '.ppm', *extra]
    if prop:
        cmd += ['--prop', prop]
    if off:
        cmd += ['--off', off]
    if act:
        cmd += ['--crowd-act', ','.join(f'{v:.6f}' if isinstance(v, float) else str(v) for v in act)]
    r = subprocess.run(cmd, capture_output=True, text=True, cwd=scratch)
    if r.returncode != 0:
        raise RuntimeError(f'{out_png}: gm-client failed:\n{r.stdout[-1500:]}\n{r.stderr[-1500:]}')
    from PIL import Image
    Image.open(out_png[:-4] + '.ppm').save(out_png)
    os.remove(out_png[:-4] + '.ppm')
    return {'png': out_png, 'frames': n, 'cmd': ' '.join(cmd), 'eye': (cam[0], cam[1], cam[2] + eye), 'yaw': cam[3],
            'feet': subject, 'facing': facing, 't': t_anim}


def main():
    scratch, client, outdir, plan = sys.argv[1], sys.argv[2], sys.argv[3], json.load(open(sys.argv[4]))
    os.makedirs(outdir, exist_ok=True)
    done = []
    start = time.time()
    for shot in plan:
        done.append(run(scratch, client, os.path.join(outdir, shot['name'] + '.png'), tuple(shot['cam']),
                        tuple(shot['subject']), shot['facing'], shot['t'],
                        tuple(shot['act']) if shot.get('act') else None, shot.get('prop', 'sword'),
                        shot.get('off', 'shield'), shot.get('state', 'blow'), tuple(shot.get('extra', ())),
                        shot.get('map', 'arena')))
        done[-1].update({k: shot[k] for k in shot if k not in done[-1]})
        print('shot', shot['name'], done[-1]['frames'], f'{time.time() - start:.0f} s', flush=True)
    json.dump(done, open(os.path.join(outdir, 'shots-' + os.path.basename(sys.argv[4])), 'w'), indent=1)


if __name__ == '__main__':
    main()
