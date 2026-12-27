"""A9 (2026-12-25): the Elder's clips in the game's own renderer: one headless offline run of the
worktree's release gm-client a moment (no window, no sound: `headless::run` opens no mixer). A7's
a7_shots.py with her body and her props, and any body of the eight for the wand's picture. A scratch
assets root (../soldier/a7_farm.py) makes a bundle that is not the committed one the one drawn. Writes
pictures under the folder given, nothing in the repository.

How a moment is placed (A7's): the crowd's clock is `N/60 - 1` after N counted frames and the
animator's runs one frame ahead of it, so a stance `t` seconds old (t a multiple of 1/60) is drawn at
N = 60 t + 59. The camera is the offline eye at `--start` (46 u over its floor, level: headless cannot
pitch), its yaw swaying by 22 sin(0.7 N / 60) degrees with a crowd on screen, so the start's yaw is given
less that much. One member alone (`--crowd-only 0`) stands 160 u ahead of `--crowd-at` and 24 u to its
right, turned 180 from facing it: she faces the crowd-at yaw. She wears the model in `--crowd-dir`.

    python3 -I a9_shots.py SCRATCHROOT CLIENT OUTDIR PLAN.json [--jobs N]
"""
import json
import math
import os
import shutil
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'soldier'))
import a7_shots as A  # noqa: E402

WORK = 'cache/art-work/A9'


def crowd_dir(root, model):
    d = os.path.join(WORK, 'crowd', model)
    src = os.path.join(root, 'assets/built/content/avatars', model + '.gmm')
    dst = os.path.join(d, model + '.gmm')
    if not os.path.isfile(dst) or open(dst, 'rb').read() != open(src, 'rb').read():
        os.makedirs(d, exist_ok=True)
        shutil.copyfile(src, dst)
    return d


def run(scratch, client, root, shot, outdir):
    out_png = os.path.join(outdir, shot['name'] + '.png')
    n = shot['frames']
    cam, subject, facing = shot['cam'], shot['subject'], shot['facing']
    px, py = A.crowd_at(subject, facing)
    eye = cam[4] if len(cam) > 4 else 46.0
    model = shot.get('model', 'elder')
    cmd = [client, '--offline', '--headless', '--size', f'{A.W}x{A.H}', '--bench', str(n),
           '--map', os.path.join(scratch, f'assets/maps/built/{shot.get("map", "arena")}.bsp'),
           '--start', f'{cam[0]:.3f},{cam[1]:.3f},{A.start_z(cam[2], eye):.4f},{cam[3] - A.sway(n):.4f}',
           '--crowd', '1', '--crowd-only', '0', '--crowd-turn', '180',
           '--crowd-at', f'{px:.3f},{py:.3f},{subject[2]:.3f},{facing:.4f}',
           '--crowd-dir', crowd_dir(root, model), '--cache-dir', os.path.join(WORK, 'model-cache', model),
           '--crowd-state', f'{shot.get("state", "cast")},0', '--screenshot', out_png[:-4] + '.ppm']
    if shot.get('prop'):
        cmd += ['--prop', shot['prop']]
    if shot.get('off'):
        cmd += ['--off', shot['off']]
    if shot.get('act'):
        cmd += ['--crowd-act', ','.join(f'{v:.6f}' if isinstance(v, float) else str(v) for v in shot['act'])]
    cmd += list(shot.get('extra', ()))
    r = subprocess.run(cmd, capture_output=True, text=True, cwd=scratch)
    if r.returncode != 0:
        raise RuntimeError(f'{out_png}: gm-client failed:\n{r.stdout[-1500:]}\n{r.stderr[-1500:]}')
    from PIL import Image
    Image.open(out_png[:-4] + '.ppm').save(out_png)
    os.remove(out_png[:-4] + '.ppm')
    done = dict(shot)
    done.update({'png': out_png, 'cmd': ' '.join(cmd), 'eye': (cam[0], cam[1], cam[2] + eye), 'yaw': cam[3],
                 'feet': subject})
    return done


def main():
    scratch, client, outdir, plan_path = sys.argv[1:5]
    root = 'the checkout-abilities-art'
    jobs = int(sys.argv[sys.argv.index('--jobs') + 1]) if '--jobs' in sys.argv else 2
    plan = json.load(open(plan_path))
    os.makedirs(outdir, exist_ok=True)
    start = time.time()
    done = []
    with ThreadPoolExecutor(max_workers=jobs) as ex:
        for k, d in enumerate(ex.map(lambda s: run(scratch, client, root, s, outdir), plan)):
            done.append(d)
            print('shot', d['name'], d['frames'], f'{time.time() - start:.0f} s', flush=True)
    json.dump(done, open(os.path.join(outdir, 'shots-' + os.path.basename(plan_path)), 'w'), indent=1)


if __name__ == '__main__':
    main()
