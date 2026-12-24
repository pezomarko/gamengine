#!/usr/bin/env python3
"""A generator's raw mesh to the kit's standard (CONTENT.md 7.8): Blender over
scripts/art/blender-gen3d.py for the rows of pieces.toml, and the results filed where each
kind's pipeline reads them.

    scripts/art/gen3d/finish.py [KEY ...] [--keep-work]

The raw meshes are `$GM_ART_WORK/raw/<key>.ply` (generate.sh puts them there). Writes
`scripts/art/gen3d/made/<key>.obj` and `.mtl` (a plate), `assets/content/models/props/<key>.glb`
(a prop), `assets/scenery/src/<key>.glb` (a scenery piece), and for a person to judge
`$GM_ART_WORK/<key>_look_front.png` and `_back.png`: the raw mesh, its flattened colours and
the finished piece side by side.
"""
import json
import os
import shutil
import subprocess
import sys
import tomllib

HERE = os.path.dirname(os.path.abspath(__file__))
ART = os.path.dirname(HERE)
ROOT = os.path.dirname(os.path.dirname(ART))
WORK = os.environ.get('GM_ART_WORK') or sys.exit('finish.py: set GM_ART_WORK to the work directory (the raw meshes are in its raw/)')
HOMES = {'prop': os.path.join(ROOT, 'assets', 'content', 'models', 'props'),
         'scenery': os.path.join(ROOT, 'assets', 'scenery', 'src'),
         'plate': os.path.join(HERE, 'made')}
PASSED = ('key', 'kind', 'triangles', 'colours', 'height', 'turn', 'frame', 'grip', 'smooth', 'texture', 'relax',
          'votes', 'keep', 'light', 'hold', 'level', 'tilt', 'girth', 'vivid', 'ao', 'ao_reach', 'soft', 'pair', 'back', 'angle', 'island_margin')


def main():
    args = [a for a in sys.argv[1:] if not a.startswith('--')]
    with open(os.path.join(HERE, 'pieces.toml'), 'rb') as f:
        rows = {r['key']: r for r in tomllib.load(f)['piece']}
    unknown = [k for k in args if k not in rows]
    if unknown:
        sys.exit(f'finish.py: pieces.toml has no row {", ".join(unknown)}')
    pieces = []
    for key in args or [k for k, r in rows.items() if r.get('shipped', True)]:
        row = rows[key]
        raw = os.path.join(WORK, 'raw', key + '.ply')
        if not os.path.isfile(raw):
            sys.exit(f'finish.py: {raw} is not there (scripts/art/gen3d/generate.sh {key})')
        piece = {k: row[k] for k in PASSED if k in row}
        piece.setdefault('texture', 256)
        piece['raw'] = raw
        pieces.append(piece)
    spec = os.path.join(WORK, 'gen3d-spec.json')
    with open(spec, 'w') as f:
        json.dump({'out': WORK, 'pieces': pieces}, f, indent=1, sort_keys=True)
    log = os.path.join(WORK, 'gen3d-blender.log')
    with open(log, 'w') as out:
        code = subprocess.run([os.path.join(ART, 'blender.sh'), os.path.join(ART, 'blender-gen3d.py'), spec],
                              stdout=out, stderr=subprocess.STDOUT, env=dict(os.environ, GM_ART_WORK=WORK)).returncode
    for line in open(log, errors='replace'):
        if line.startswith('GEN3D') or 'Traceback' in line or line.startswith(('  File', 'Error')):
            print('   ', line.rstrip())
    if code != 0:
        sys.exit(f'finish.py: Blender failed; the log is {log}')
    for piece in pieces:
        home = HOMES[piece['kind']]
        os.makedirs(home, exist_ok=True)
        for ext in (('.obj', '.mtl') if piece['kind'] == 'plate' else ('.glb',)):
            shutil.copyfile(os.path.join(WORK, piece['key'] + ext), os.path.join(home, piece['key'] + ext))
            print(f'{piece["key"]}: {os.path.relpath(os.path.join(home, piece["key"] + ext), ROOT)}')


if __name__ == '__main__':
    main()
