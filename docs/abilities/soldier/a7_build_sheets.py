"""A7 (2026-12-24): the contact sheets of a shot folder (a7_plans.py's plans run by a7_shots.py): for
each clip one sheet a camera (rows 64 Hz and 20 Hz, the moments in order, the strike framed), and
the strike sheets.

    python3 -I a7_build_sheets.py ROOT SHOTDIR OUTDIR [PREFIX]
"""
import collections
import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))


def sheet(root, d, rows, out, scale=None):
    path = os.path.join(d, 'rows-' + os.path.basename(out)[:-4] + '.json')
    json.dump(rows, open(path, 'w'))
    cmd = [sys.executable, '-I', os.path.join(HERE, 'a7_sheets.py'), root, d, out, path]
    if scale:
        cmd += ['--scale', str(scale)]
    r = subprocess.run(cmd, capture_output=True, text=True)
    print(r.stdout.strip() or r.stderr[-800:])


def label(s):
    st = {'windup': 'WINDUP', 'swing': 'SWING', 'recover': 'RECOVER', 'cast': 'CAST', 'after': 'IDLE', 'own': ''}[s['stance']]
    if s['label'] in ('idle before',):
        return 'idle'
    return f'{s["label"]}\n{st} {s["tau"] * 1000:.0f} ms'


def main():
    root, d, outdir = sys.argv[1:4]
    prefix = sys.argv[4] if len(sys.argv) > 4 else ''
    os.makedirs(outdir, exist_ok=True)
    shots = []
    for f in sorted(os.listdir(d)):
        if f.startswith('shots-') and f.endswith('.json'):
            shots += json.load(open(os.path.join(d, f)))
    by = collections.OrderedDict()
    for s in shots:
        parts = os.path.basename(s['png'])[:-4].split('-')
        if parts[0] in ('far', 'strike'):
            continue
        clip, cam = parts[0], parts[1]
        by.setdefault((clip, cam), collections.OrderedDict()).setdefault(s['rate'], []).append(
            [os.path.basename(s['png'])[:-4], label(s), bool(s.get('strike'))])
    for (clip, cam), r in by.items():
        rows = [[f'{clip}\n{cam}\n' + (f'{hz} Hz' if hz != 'own' else 'own speed'), items] for hz, items in r.items()]
        sheet(root, d, rows, os.path.join(outdir, f'{prefix}{clip}-{cam}.png'))


if __name__ == '__main__':
    main()
