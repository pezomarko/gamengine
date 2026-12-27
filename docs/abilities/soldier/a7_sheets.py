"""A7 (2026-12-24): contact sheets of the shots a7_shots.py took (A5's a5_sheets.py for his body).
Each tile is the frame cropped round him at the frame's own pixels (1920x1080 captures, nothing
scaled unless `--scale`), labelled with the moment (the stance, how long it has lasted, the clip
time it shows); a strike tile is framed in red and carries a ring where his posed skin puts the
sword's tip (or the shield's boss, or the right fist) at that moment (a7_fk.py, the clip unblended),
projected through the shot's own camera: where the trail and the crescent will be drawn from.

    python3 -I a7_sheets.py ROOT SHOTDIR OUT.png ROWS.json [--scale S] [--box HALF,LOW,HIGH]

ROWS.json: [[row label, [[shot name, tile label, mark], ...]], ...]
"""
import json
import math
import os
import sys

from PIL import Image, ImageDraw, ImageFont

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import a7_fk  # noqa: E402
import a7_shots  # noqa: E402

FONT = '/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf'
BOLD = '/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf'
ANCHOR = {'shield_bash': 'BOSS', 'fists': 'FIST_R', 'fists_2': 'FIST_R'}


def box(shot, half=58.0, low=-4.0, high=86.0):
    eye, yaw, feet = shot['eye'], shot['yaw'], shot['feet']
    s, c = math.sin(math.radians(yaw)), math.cos(math.radians(yaw))
    right = (s, -c)
    pts = []
    for a in (-half, half):
        for z in (low, high):
            for d in (-30.0, 30.0):
                p = (feet[0] + right[0] * a + c * d, feet[1] + right[1] * a + s * d, feet[2] + z)
                q = a7_shots.project(eye, yaw, p)
                if q:
                    pts.append(q)
    xs, ys = [p[0] for p in pts], [p[1] for p in pts]
    return [max(0, int(min(xs))), max(0, int(min(ys))), min(1920, int(max(xs))), min(1080, int(max(ys)))]


def anchor_at(body, shot):
    """The strike's anchor (world) at the shot's moment: the clip's pose at the clip time the
    stance shows, unblended."""
    key = shot.get('clip')
    if not key or shot.get('stance') in (None, 'after', 'own'):
        return None
    clip = body.clip(key)
    act = tuple(shot['act'][:3])
    s = a7_fk.stance_seconds(clip, {'cast': 'cast'}.get(shot['stance'], shot['stance']), shot['tau'], act)
    rot, off = clip.sample(s, body.hips_z)
    p = body.points(rot, off)
    what = ANCHOR.get(shot.get('ability'), 'TIP')
    return a7_shots.to_world(shot['feet'], shot['facing'], p[what]), s


def main():
    root, shotdir, out, rows_file = sys.argv[1:5]
    scale = float(sys.argv[sys.argv.index('--scale') + 1]) if '--scale' in sys.argv else 1.0
    bx = (58.0, -4.0, 86.0)
    if '--box' in sys.argv:
        bx = tuple(float(v) for v in sys.argv[sys.argv.index('--box') + 1].split(','))
    shots = {}
    for f in os.listdir(shotdir):
        if f.endswith('.json') and f.startswith('shots-'):
            for s in json.load(open(os.path.join(shotdir, f))):
                shots[os.path.basename(s['png'])[:-4]] = s
    rows = json.load(open(rows_file))
    body = a7_fk.Soldier(root)
    font, bold = ImageFont.truetype(FONT, 17), ImageFont.truetype(BOLD, 22)
    tiles, width = [], 0
    for label, items in rows:
        row = []
        for name, tlabel, mark in items:
            s = shots[name]
            im = Image.open(s['png']).convert('RGB')
            x0, y0, x1, y1 = box(s, *bx)
            crop = im.crop((x0, y0, x1, y1))
            d = ImageDraw.Draw(crop)
            if mark:
                got = anchor_at(body, s)
                if got:
                    q = a7_shots.project(s['eye'], s['yaw'], got[0])
                    if q:
                        cx, cy = q[0] - x0, q[1] - y0
                        d.ellipse((cx - 9, cy - 9, cx + 9, cy + 9), outline=(255, 40, 40), width=2)
            if scale != 1.0:
                crop = crop.resize((int(crop.width * scale), int(crop.height * scale)), Image.LANCZOS)
            row.append((crop, tlabel, mark))
        tiles.append((label, row))
        width = max(width, sum(c.width + 6 for c, _, _ in row) + 210)
    th = max(c.height for _, row in tiles for c, _, _ in row) + 52
    sheet = Image.new('RGB', (width, th * len(tiles) + 10), (24, 24, 28))
    d = ImageDraw.Draw(sheet)
    y = 6
    for label, row in tiles:
        for k, line in enumerate(label.split('\n')):
            d.text((8, y + th // 2 - 40 + 26 * k), line, fill=(235, 235, 235), font=bold)
        x = 210
        for crop, tlabel, mark in row:
            sheet.paste(crop, (x, y + 46))
            for k, line in enumerate(tlabel.split('\n')[:2]):
                d.text((x + 4, y + 2 + 21 * k), line, fill=(255, 90, 90) if mark else (220, 220, 220), font=font)
            if mark:
                d.rectangle((x - 2, y + 44, x + crop.width + 1, y + 46 + crop.height + 1), outline=(230, 30, 30), width=3)
            x += crop.width + 6
        y += th
    sheet.save(out)
    print(out, sheet.size)


if __name__ == '__main__':
    main()
