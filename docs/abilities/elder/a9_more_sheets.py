"""A9 (2026-12-25): the other sheets of a shot folder: every strike of the kit side by side, one sheet a camera
(the casts at their release at 64 Hz and the Block held); the first frames of each cast at 10 m and 30 m from
the front and from behind (the idle, the first, second and third drawn frames, the release); and the wand's
release on each of the eight bodies, one picture a body and one of all eight.

    python3 -I a9_more_sheets.py ROOT SHOTDIR OUTDIR
"""
import json
import os
import sys

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import a9_fk  # noqa: E402
import a9_plans  # noqa: E402
import a9_sheets  # noqa: E402

ORDER = ['wand_zap', 'mend_lift', 'flick_focus', 'field_plant', 'field_raise', 'purify_wash', 'ward']
TITLE = {'wand_zap': 'Wand', 'mend_lift': 'Mend', 'purify_wash': 'Purify', 'field_plant': 'Briar Patch',
         'field_raise': 'Healing Spring', 'flick_focus': 'Thorn Flick', 'ward': 'Block (held)'}


def main():
    root, d, outdir = sys.argv[1:4]
    os.makedirs(outdir, exist_ok=True)
    body = a9_fk.Elder(root)
    shots = {}
    for f in sorted(os.listdir(d)):
        if f.startswith('shots-') and f.endswith('.json'):
            for s in json.load(open(os.path.join(d, f))):
                shots[os.path.basename(s['png'])[:-4]] = s
    for cam in a9_plans.CAMERAS:
        items = []
        for clip in ORDER:
            s = shots.get(f'strike-{cam}-{clip}')
            if s:
                s = dict(s, label=TITLE[clip])
                items.append(s)
        if items:
            a9_sheets.sheet(body, [[f'every strike\n{cam}', items]], os.path.join(outdir, f'strikes-all-{cam}.png'))
    for dist, name in ((320, '10m'), (960, '30m')):
        rows = []
        for side in ('front', 'behind'):
            for clip in ORDER[:-1]:
                items = [dict(shots[f'far-{dist}-{side}-{clip}-{i}']) for i in range(5) if f'far-{dist}-{side}-{clip}-{i}' in shots]
                if items:
                    rows.append([f'{TITLE[clip]}\n{side}', items])
        if rows:
            box = (28.0, -3.0, 66.0)
            a9_sheets.sheet(body, rows, os.path.join(outdir, f'first-frames-{name}.png'), box)
    rows = []
    for b in a9_plans.BODIES:
        items = [shots[n] for n in sorted(shots) if n.startswith(f'body-{b}-')]
        if items:
            for s in items:
                s['label'] = s['label'].replace('\n', ' ') + ' ' + s['name'].split('-')[2]
            a9_sheets.sheet(body, [[f'{b}\nwith the wand', items]], os.path.join(outdir, f'wand-{b}.png'))
            rows.append([f'{b}', items])
    if rows:
        a9_sheets.sheet(body, rows, os.path.join(outdir, 'wand-every-body.png'))


if __name__ == '__main__' and '--frames' not in sys.argv and '--zoom' not in sys.argv:
    main()


def frames_sheets(root, d, outdir):
    """Every frame of each clip at its own speed (a9_plans.py `frames`): one sheet a clip, a row a camera
    (the front three quarters on her left, and her right side), split into rows of at most 13 frames."""
    body = a9_fk.Elder(root)
    shots = {}
    for f in sorted(os.listdir(d)):
        if f.startswith('shots-') and f.endswith('.json'):
            for s in json.load(open(os.path.join(d, f))):
                shots[os.path.basename(s['png'])[:-4]] = s
    clips = sorted({n.split('-')[1] for n in shots if n.startswith('frames-')})
    for clip in clips:
        rows = []
        for cam, cname in (('fl', 'front left'), ('r', 'right')):
            items = [shots[n] for n in sorted(shots) if n.startswith(f'frames-{clip}-{cam}-')]
            for s in items:
                s['label'] = s['label'].split('\n')[-1]
            for k in range(0, len(items), 13):
                rows.append([f'{clip}\n{cname}\nframes {k}..', items[k:k + 13]])
        a9_sheets.sheet(body, rows, os.path.join(outdir, f'frames-{clip}.png'), (26.0, -3.0, 64.0))


if __name__ == '__main__' and len(sys.argv) > 4 and sys.argv[4] == '--frames':
    frames_sheets(*sys.argv[1:4])


def zoom_sheets(root, d, outdir):
    """Every frame of each clip, cropped close round her arms and props at the frames' own pixels: for
    looking at the hands, the wrists and the props frame by frame (one sheet a clip, a row a camera)."""
    body = a9_fk.Elder(root)
    shots = {}
    for f in sorted(os.listdir(d)):
        if f.startswith('shots-') and f.endswith('.json'):
            for s in json.load(open(os.path.join(d, f))):
                shots[os.path.basename(s['png'])[:-4]] = s
    clips = sorted({n.split('-')[1] for n in shots if n.startswith('frames-')})
    for clip in clips:
        rows = []
        for cam, cname in (('fl', 'front left'), ('r', 'right')):
            items = [shots[n] for n in sorted(shots) if n.startswith(f'frames-{clip}-{cam}-')]
            for s in items:
                s['label'] = s['label'].split('\n')[-1].split(' (')[0]
            for k in range(0, len(items), 17):
                rows.append([f'{clip}\n{cname}\n{k}..', items[k:k + 17]])
        a9_sheets.sheet(body, rows, os.path.join(outdir, f'zoom-{clip}.png'), (19.0, 14.0, 64.0))


if __name__ == '__main__' and len(sys.argv) > 4 and sys.argv[4] == '--zoom':
    zoom_sheets(*sys.argv[1:4])
