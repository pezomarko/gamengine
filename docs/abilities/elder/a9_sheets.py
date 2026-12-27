"""A9 (2026-12-25): contact sheets of the shots a9_shots.py took (A7's a7_sheets.py for her body). Each tile
is the frame cropped round her at the frame's own pixels (1920x1080 captures, nothing scaled), labelled
with the moment; a strike tile is framed in red and carries rings where her posed skin puts the wand's
tip (red; the right palm for Thorn Flick, cast with the wand off) and the book's centre (yellow) at that moment (a9_fk.py, the clip unblended), projected through
the shot's own camera: where the effects' glows are anchored (ELDER-KIT.md 0.4).

    python3 -I a9_sheets.py ROOT SHOTDIR OUTDIR [PREFIX]      one sheet a clip and camera
"""
import collections
import json
import math
import os
import sys

from PIL import Image, ImageDraw, ImageFont

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, '..', 'soldier'))
import a9_fk  # noqa: E402
import a7_fk  # noqa: E402
import a7_shots  # noqa: E402
import a7_sheets  # noqa: E402

FONT = '/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf'
BOLD = '/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf'
HOLD_RATE = 0.5


def guard_seconds(clip, t):
    end = clip.seconds()
    s = clip.strike if clip.strike is not None else end
    r = clip.rest if clip.rest is not None else end
    if t < s or r <= s:
        return min(t, s)
    span = r - s
    u = ((t - s) * HOLD_RATE) % (2 * span)
    return s + (u if u < span else 2 * span - u)


def clip_time(body, s):
    key = s.get('clip')
    if not key or s.get('state') not in ('cast', 'guard'):
        return None
    clip = body.clip(key)
    if s['state'] == 'guard':
        return guard_seconds(clip, s['tau'])
    act = tuple(s['act'][:3])
    return a7_fk.stance_seconds(clip, 'cast', s['tau'], act)


def anchors(body, s):
    t = clip_time(body, s)
    if t is None:
        return None
    rot, off = body.pose_at(s['clip'], t)
    p = body.points(rot, off)
    tip = 'PALM_R' if s['clip'] == 'flick_focus' else 'TIP'   # Thorn Flick is cast with the wand off
    return {'TIP': a7_shots.to_world(s['feet'], s['facing'], p[tip]),
            'BOOK': a7_shots.to_world(s['feet'], s['facing'], p['BOOK'])}, t


def label(s):
    return s['label']


def sheet(body, rows, out, bx=(28.0, -3.0, 66.0)):
    font, bold = ImageFont.truetype(FONT, 17), ImageFont.truetype(BOLD, 22)
    tiles, width = [], 0
    for rlabel, items in rows:
        row = []
        for s in items:
            im = Image.open(s['png']).convert('RGB')
            x0, y0, x1, y1 = a7_sheets.box(s, *bx)
            crop = im.crop((x0, y0, x1, y1))
            d = ImageDraw.Draw(crop)
            if s.get('strike'):
                got = anchors(body, s)
                if got:
                    for k, colour in (('TIP', (255, 40, 40)), ('BOOK', (255, 220, 40))):
                        q = a7_shots.project(s['eye'], s['yaw'], got[0][k])
                        if q:
                            cx, cy = q[0] - x0, q[1] - y0
                            d.ellipse((cx - 8, cy - 8, cx + 8, cy + 8), outline=colour, width=2)
            row.append((crop, label(s), bool(s.get('strike'))))
        tiles.append((rlabel, row))
        width = max(width, sum(c.width + 6 for c, _, _ in row) + 210)
    th = max(c.height for _, row in tiles for c, _, _ in row) + 52
    img = Image.new('RGB', (width, th * len(tiles) + 10), (24, 24, 28))
    d = ImageDraw.Draw(img)
    y = 6
    for rlabel, row in tiles:
        for k, line in enumerate(rlabel.split('\n')):
            d.text((8, y + th // 2 - 40 + 26 * k), line, fill=(235, 235, 235), font=bold)
        x = 210
        for crop, tlabel, mark in row:
            img.paste(crop, (x, y + 46))
            for k, line in enumerate(tlabel.split('\n')[:2]):
                d.text((x + 4, y + 2 + 21 * k), line, fill=(255, 90, 90) if mark else (220, 220, 220), font=font)
            if mark:
                d.rectangle((x - 2, y + 44, x + crop.width + 1, y + 46 + crop.height + 1), outline=(230, 30, 30), width=3)
            x += crop.width + 6
        y += th
    img.save(out)
    print(out, img.size)


def main():
    root, d, outdir = sys.argv[1:4]
    prefix = sys.argv[4] if len(sys.argv) > 4 else ''
    os.makedirs(outdir, exist_ok=True)
    body = a9_fk.Elder(root)
    shots = []
    for f in sorted(os.listdir(d)):
        if f.startswith('shots-') and f.endswith('.json'):
            shots += json.load(open(os.path.join(d, f)))
    by = collections.OrderedDict()
    for s in shots:
        parts = os.path.basename(s['png'])[:-4].split('-')
        if parts[0] in ('far', 'strike', 'body', 'frames'):
            continue
        by.setdefault((parts[0], parts[1]), collections.OrderedDict()).setdefault(str(s.get('rate')), []).append(s)
    names = {'64': '64 Hz', '20': '20 Hz', 'own': 'own speed', 'move': 'on the move'}
    for (clip, cam), r in by.items():
        rows = [[f'{clip}\n{cam}\n{names.get(rate, rate)}', items] for rate, items in r.items()]
        sheet(body, rows, os.path.join(outdir, f'{prefix}{clip}-{cam}.png'))


if __name__ == '__main__':
    main()
