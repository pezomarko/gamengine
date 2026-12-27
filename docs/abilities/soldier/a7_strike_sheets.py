"""A7 (2026-12-24): the strike sheets from the blows' shots: for each camera, the chain's three strikes
side by side (the Sword, the Backcut, the Downcut: each the frame before its strike, the strike's
first frame, and 0.03 s on), and every strike of his kit (the strike's first frame at 64 Hz).
Also the far sheet: the first frames of each wind-up at 10 m and 30 m, from the front and behind.

    python3 -I a7_strike_sheets.py ROOT BLOWDIR FARDIR OUTDIR
"""
import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT, D, FAR, OUT = sys.argv[1:5]
NAMES = {'sword_cut': 'Sword', 'backcut': 'Backcut', 'cut': 'Downcut', 'lunge': 'Thrust', 'bash_drawn': 'Shield Bash',
         'mighty': 'Mighty Strike', 'wave_cut': 'Illusion Slash', 'round_cut': 'Break Armor', 'punch_drawn': 'Fists',
         'hook': 'Hook'}


def sheet(d, rows, out, box=None):
    path = os.path.join(d, 'rows-' + os.path.basename(out)[:-4] + '.json')
    json.dump(rows, open(path, 'w'))
    cmd = [sys.executable, '-I', os.path.join(HERE, 'a7_sheets.py'), ROOT, d, out, path]
    if box:
        cmd += ['--box', box]
    r = subprocess.run(cmd, capture_output=True, text=True)
    print(r.stdout.strip() or r.stderr[-600:])


shots = {}
for f in os.listdir(D):
    if f.startswith('shots-') and f.endswith('.json'):
        for s in json.load(open(os.path.join(D, f))):
            shots[os.path.basename(s['png'])[:-4]] = s


def find(clip, cam, rate, label):
    for name, s in sorted(shots.items()):
        if name.startswith(f'{clip}-{cam}-{rate}-') and s['label'] == label:
            return name
    return None


for cam in ('action', 'classic', 'front'):
    rows = []
    for clip in ('sword_cut', 'backcut', 'cut'):
        items = []
        for label, mark in (('wind-up end', False), ('STRIKE', True), ('active mid', False), ('active end', False)):
            n = find(clip, cam, 64, label)
            if n:
                items.append([n, f'{NAMES[clip]}: {label.lower()}', mark])
        rows.append([f'{NAMES[clip]}\n{cam}\n64 Hz', items])
    sheet(D, rows, os.path.join(OUT, f'chain-strikes-{cam}.png'))
    items = []
    for clip in NAMES:
        n = find(clip, cam, 64, 'STRIKE' if clip != 'wave_cut' else 'RELEASE')
        if n:
            items.append([n, NAMES[clip], True])
    sheet(D, [[f'every strike\n{cam}\n64 Hz', items[:5]], ['', items[5:]]], os.path.join(OUT, f'strikes-all-{cam}.png'))

far = {}
for f in os.listdir(FAR):
    if f.startswith('shots-') and f.endswith('.json'):
        for s in json.load(open(os.path.join(FAR, f))):
            far[os.path.basename(s['png'])[:-4]] = s
shots = far
for dist in (320, 960):
    rows = []
    for side in ('front', 'behind'):
        for clip in NAMES:
            items = [[f'far-{dist}-{side}-{clip}-{i}', lab, False] for i, lab in enumerate(('idle', 'first frame', '2nd frame', '3rd frame', '5th frame'))
                     if f'far-{dist}-{side}-{clip}-{i}' in far]
            rows.append([f'{NAMES[clip]}\n{side}\n{dist // 32} m', items])
    sheet(FAR, rows, os.path.join(OUT, f'first-frames-{dist // 32}m.png'), box='40,-4,84')
