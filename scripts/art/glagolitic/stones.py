#!/usr/bin/env python3
"""The monastery's Glagolitic stones (docs/CONTENT.md 14.6j): the 32 plaques of the cloister,
the lintel over the church's west door, the slab and the altar's front in the church, and the
bell tower's date stone, as scenery models with a painted atlas. What each stone carries, letter
by letter, is the designer's sheet of 2026-12-30 (kept outside the repository: "Glagolitic
sheet: the monastery's five stones, letter by letter"), checked against its sources by a tester;
every text below is held to the sheet's own check string before anything is drawn.

    scripts/art/glagolitic/stones.py              every stone's .glb into assets/scenery/src, the
                                                  six lit letters' plaques with them (<key>_lit:
                                                  the state a prop condition draws in the plain
                                                  one's place, 2026-12-31, TB-222)
    scripts/art/glagolitic/stones.py --lit DIR    the six lit ones alone, into DIR
    scripts/art/glagolitic/stones.py --check      the texts against the sheet's check strings
    scripts/art/glagolitic/stones.py --round FONT the round letters' masks (round.png, round.json)
                                                  from the font file Shafarik-Regular.ttf

Then `gm-tools art build` and `gm-tools art check --built assets/built/content/world`, as
scripts/art/scenery.py does after Blender. Run with the art pipelines' Python (the venv
scripts/art/build.py makes: numpy and Pillow at the versions of scripts/art/requirements.txt).

Two hands. The cloister's letters and the lintel are the round hand, drawn from the font
Shafarik (SIL Open Font License 1.1; the masks in round.png are pictures made with it, not the
font). The slab, the curse on the altar and the date are the Baška tablet's hand, this
project's own strokes (baska.py). A letter is a groove: darker than the stone, its upper wall in
shade and its lower wall catching the light, painted into the atlas (the renderer has no relief).

The same files give the same bytes: no clock, no random source (the stone's grain is a hash of
the texel's place), the PNG written here (zlib 9), the .glb's JSON with sorted keys.
"""
import hashlib
import json
import math
import os
import struct
import sys
import zlib

import numpy as np
from PIL import Image, ImageDraw

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(HERE)))
OUT = os.path.join(ROOT, 'assets', 'scenery', 'src')
sys.dont_write_bytecode = True
sys.path.insert(0, HERE)
from baska import GLYPHS, LETTER, TITLO  # noqa: E402

U = 32.0                    # units a metre
SS = 4                      # each texel drawn as SS x SS and averaged down

# ------------------------------------------------------------------------------- the texts
# The sheet's check strings, exactly the letters cut, in order (U+00B7 a dot that marks a
# number, U+0483 a titlo over the letter before it).
CLOISTER_CHECK = 'ⰀⰁⰂⰃⰄⰅⰆⰇⰈⰉⰋⰌⰍⰎⰏⰐⰑⰒⰓⰔⰕⰖⰗⰘⰙⰛⰜⰝⰞⰟⰡⰣ'
LINTEL_CHECK = 'ⰻⱄⰽⱁⱀⰹ ⰱⱑ ⱄⰾⱁⰲⱁ'
SLAB_CHECK = 'ⰰⰸⱏⱁⱂⱝⱅⱏⰴⰱⱃⱁⰲⰻⱅⱏⰸⱏⰴⱝⱈⱏⱌⱃⱑⰽⱏⰲⱏⱄⰻⱓⰻⱄⰲⱁⰵⱓⰱⱃⱝⱅⰻⱓⱄⱏⰴⰵⰲⰵⱅⰻⱓ'
CURSE_CHECK = 'ⰴⰰⰻⰶⰵⱅⱁⱂⱁⱃⰵⱍⰵⰽⰾⱏⱀⰻⰻⰱⱁⰻ·ⰱⰹ·ⰰⱂⰾⰰⰻ·ⰳ·ⰵⰲⰰⰼⰾⰻⱄⱅⰻⰻⱄⱅ҃ⰰⱑⰾⱆⱌⰻⱑⰰⱞⱀⱏ'
YEAR_CHECK = '·ⱍ҃·ⱂ҃·ⰶ҃·'

# The cloister: one capital on the garth face of each arcade pier, clockwise seen from above,
# Az on the north-east pier and the east arcade running south (the sheet's stone 1). A pier is
# (x, y) in the piece's units; its arcade says the face: east arcade the west face, south the
# north face, west the east face, north the south face.
CLOISTER = []
for _n, _y in enumerate((512, 384, 256, 128, 0, -128, -256, -384)):
    CLOISTER.append((CLOISTER_CHECK[_n], (512, _y), 'east'))
for _n, _x in enumerate((512, 384, 256, 128, 0, -128, -256, -384)):
    CLOISTER.append((CLOISTER_CHECK[8 + _n], (_x, -512), 'south'))
for _n, _y in enumerate((-512, -384, -256, -128, 0, 128, 256, 384)):
    CLOISTER.append((CLOISTER_CHECK[16 + _n], (-512, _y), 'west'))
for _n, _x in enumerate((-512, -384, -256, -128, 0, 128, 256, 384)):
    CLOISTER.append((CLOISTER_CHECK[24 + _n], (_x, 512), 'north'))
# The six letters a newcomer's answers light, each a model of its own (the sheet: the six on
# the east arcade); the other 26 in four models of neighbouring piers.
LIT = ['az', 'buki', 'vidi', 'glagolje', 'dobro', 'jest']
GROUPS = {
    # key: (the letters' numbers, 1 to 32; the model's origin in the piece's units)
    'glag_plaques_se': (range(7, 13), (320.0, -372.0)),
    'glag_plaques_sw': (range(13, 21), (-241.0, -320.0)),
    'glag_plaques_nw': (range(21, 29), (-320.0, 241.0)),
    'glag_plaques_ne': (range(29, 33), (192.0, 400.0)),
}
# An arcade's plaque: the direction it faces (its yaw) and the pier's face it is on.
ARCADE = {'east': (180.0, (-16, 0)), 'south': (90.0, (0, 16)), 'west': (0.0, (16, 0)),
          'north': (270.0, (0, -16))}


def words(*ws):
    """Words of form keys; `^` after a key is a titlo over it."""
    return [[(k.rstrip('^'), k.endswith('^')) for k in w.split()] for w in ws]


# The slab: Dobrovit's sentence (the tablet's lines 9 to 11), the tablet's forms place by place.
SLAB = words('a z jer', 'o p a3 t jer', 'd b r O v I t jer', 'z jer d a3 h jer', 'c_ring r jat k jer v jer',
             's i ju', 'i', 's v O e ju', 'b r a3 T I ju', 's jer', 'd e v e t i ju')
# The altar's front: the tablet's curse (lines 7 and 8); poreče with six letters, as every
# edition prints it (the orchestrator's decision of 2026-12-30).
CURSE = words('d a', 'i zh e', 't O', 'p o r e ch e', 'k l jer n i', 'i', 'b o', 'i', 'dot b izh dot',
              'a p l a', 'i', 'dot g dot', 'e v a dj l i s t i', 'i', 's t^ a jat', 'l u c_box i jat',
              'a M n jer')
# The bell tower's date: 1000 + 90 + 7 = 1097, each letter between dots with a titlo over it.
YEAR = words('dot ch^ dot p^ dot zh^ dot')


def typed(ws):
    """A Baška text as the sheet types it."""
    return ''.join(chr(LETTER[k]) + ('҃' if t else '') for w in ws for k, t in w)


def check_texts():
    """Every stone's text is its check string, and the cloister's 32 are the sheet's order."""
    wrong = []
    for name, ws, want in (('slab', SLAB, SLAB_CHECK), ('altar', CURSE, CURSE_CHECK), ('year', YEAR, YEAR_CHECK)):
        if typed(ws) != want:
            wrong.append(f'{name}: {typed(ws)} is not the sheet\'s {want}')
    if ''.join(c for c, _, _ in CLOISTER) != CLOISTER_CHECK or len(CLOISTER) != 32:
        wrong.append('cloister: not the sheet\'s 32 letters')
    letters = [c for c in CURSE_CHECK if c not in '·҃']
    if len(letters) != 53 or len([c for c in SLAB_CHECK]) != 53:
        wrong.append('the slab and the altar are 53 letters each')
    if wrong:
        sys.exit('stones: ' + '\nstones: '.join(wrong))
    return [f'cloister: {CLOISTER_CHECK} (32)', f'lintel: {LINTEL_CHECK}', f'slab: {SLAB_CHECK} (53)',
            f'altar: {CURSE_CHECK} (53 letters)', f'year: {YEAR_CHECK}']


# ------------------------------------------------------------------------------- the round hand
FONT_SHA256 = '1cf4c30a0ec22807b8fa9d3cf47a60f742ef9e658b9959a61099e31dc17b0f2a'
FONT_FROM = ('https://github.com/slavonic/Shafarik, fonts/ttf/Shafarik-Regular.ttf at commit 95560f992985 '
             '(2025-06-13), font version 1.001')
EM_PX = 400                 # the masks' font size, pixels an em


def make_round(font_path):
    """round.png (every mask, packed) and round.json (where each is, its ink box in pixels of
    an em of EM_PX, the lintel's advance) from the font file."""
    from PIL import ImageFont
    data = open(font_path, 'rb').read()
    if hashlib.sha256(data).hexdigest() != FONT_SHA256:
        sys.exit(f'stones: {font_path} is not the font the stones were drawn with ({FONT_FROM})')
    f = ImageFont.truetype(font_path, EM_PX)
    items = [('lintel', LINTEL_CHECK)] + [(f'{ord(c):04x}', c) for c in CLOISTER_CHECK]
    masks = {}
    for name, text in items:
        x0, y0, x1, y1 = f.getbbox(text)
        im = Image.new('L', (x1 - x0, y1 - y0), 0)
        ImageDraw.Draw(im).text((-x0, -y0), text, font=f, fill=255)
        masks[name] = (im, [x0, y0, x1, y1], f.getlength(text))
    # The lintel's line on top, the 32 letters in rows of 8 under it.
    lw, lh = masks['lintel'][0].size
    cell = max(max(m[0].size) for k, m in masks.items() if k != 'lintel') + 4
    sheet = Image.new('L', (max(lw, 8 * cell), lh + 4 + 4 * cell), 0)
    index = {'font': FONT_FROM, 'sha256': FONT_SHA256, 'em_px': EM_PX, 'masks': {}}
    for n, (name, _) in enumerate(items):
        im, box, adv = masks[name]
        at = (0, 0) if name == 'lintel' else (((n - 1) % 8) * cell, lh + 4 + ((n - 1) // 8) * cell)
        sheet.paste(im, at)
        index['masks'][name] = {'rect': [at[0], at[1], im.size[0], im.size[1]], 'ink': box, 'advance': adv}
    sheet.save(os.path.join(HERE, 'round.png'), optimize=True)
    with open(os.path.join(HERE, 'round.json'), 'w') as out:
        json.dump(index, out, indent=1, sort_keys=True)
        out.write('\n')
    print(f'stones: round.png {sheet.size[0]} x {sheet.size[1]}, {len(items)} masks')


def round_masks():
    index = json.load(open(os.path.join(HERE, 'round.json')))
    sheet = Image.open(os.path.join(HERE, 'round.png'))
    sheet.load()
    out = {}
    for name, m in index['masks'].items():
        x, y, w, h = m['rect']
        out[name] = (sheet.crop((x, y, x + w, y + h)), m['ink'], m['advance'])
    return index['em_px'], out


# ------------------------------------------------------------------------------- painting
# The stone: a pale dressed limestone, a notch warmer and lighter than the piers' wall; the
# groove's floor and walls as fractions of it; the lit letter's gold.
STONE = (190, 176, 150)
GOLD = (236, 186, 84)
LIGHT = (-0.45, -0.89)      # towards the light in the face's plane (x right, y down): from above


def linear(c):
    c = np.asarray(c, dtype=np.float64) / 255.0
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


def srgb8(lin):
    lin = np.clip(lin, 0.0, 1.0)
    s = np.where(lin <= 0.0031308, lin * 12.92, 1.055 * lin ** (1 / 2.4) - 0.055)
    return np.clip(np.rint(s * 255.0), 0, 255).astype(np.uint8)


def _hash(ix, iy, seed):
    h = (ix.astype(np.uint32) * np.uint32(0x8DA6B343)) ^ (iy.astype(np.uint32) * np.uint32(0xD8163841)) \
        ^ np.uint32(seed & 0xFFFFFFFF)
    h ^= h >> np.uint32(13)
    h *= np.uint32(0x5BD1E995)
    h ^= h >> np.uint32(15)
    return h.astype(np.float64) / 4294967296.0


def value_noise(xm, ym, cell, seed):
    """Smooth noise in 0..1 over the face's metres, a lattice of `cell` metres."""
    gx, gy = xm / cell, ym / cell
    ix, iy = np.floor(gx), np.floor(gy)
    fx, fy = gx - ix, gy - iy
    fx, fy = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)
    ix, iy = ix.astype(np.int64) + 4096, iy.astype(np.int64) + 4096
    a, b = _hash(ix, iy, seed), _hash(ix + 1, iy, seed)
    c, d = _hash(ix, iy + 1, seed), _hash(ix + 1, iy + 1, seed)
    return (a * (1 - fx) + b * fx) * (1 - fy) + (c * (1 - fx) + d * fx) * fy


def blur(a, r):
    """Three box passes of radius r pixels along each axis: near enough a Gaussian of r."""
    r = max(1, int(round(r)))
    for axis in (0, 1):
        for _ in range(3):
            pad = [(0, 0), (0, 0)]
            pad[axis] = (r + 1, r)
            c = np.cumsum(np.pad(a, pad, mode='edge'), axis=axis)
            a = (np.take(c, range(2 * r + 1, c.shape[axis]), axis=axis)
                 - np.take(c, range(0, c.shape[axis] - 2 * r - 1), axis=axis)) / (2 * r + 1)
    return a


class Face:
    """A face's picture: w by h metres drawn over px_w by px_h texels with `pad` texels of stone
    round it, its letters a mask drawn at SS times the texels."""

    def __init__(self, w, h, px_w, px_h, pad=3):
        self.w, self.h, self.px_w, self.px_h, self.pad = w, h, px_w, px_h, pad
        self.sx, self.sy = px_w / w * SS, px_h / h * SS       # mask pixels a metre
        self.mask = Image.new('L', ((px_w + 2 * pad) * SS, (px_h + 2 * pad) * SS), 0)
        self.draw = ImageDraw.Draw(self.mask)

    def at(self, x, y):
        """A point of the face (metres, from its top left) in the mask's pixels."""
        return ((x / self.w * self.px_w + self.pad) * SS, (y / self.h * self.px_h + self.pad) * SS)

    def paste(self, im, x, y, w, h):
        """A mask over the box from (x, y), w by h metres."""
        (a, b), (c, d) = self.at(x, y), self.at(x + w, y + h)
        size = (max(1, int(round(c - a))), max(1, int(round(d - b))))
        im = im.resize(size, Image.LANCZOS)
        self.mask.paste(255, (int(round(a)), int(round(b))), im)

    def strokes(self, strokes, x, y, body, width, xscale=1.0):
        """One of baska.py's glyphs, its body's top left at (x, y), `body` metres high, its
        grooves `width` metres wide, round at their ends and joints."""
        r = width * self.sx / 2
        for pts, closed, dot in paths(strokes):
            P = [self.at(x + px * body * xscale, y + py * body) for px, py in pts]
            if dot:
                rr = dot * body * self.sx
                self.draw.ellipse([P[0][0] - rr, P[0][1] - rr, P[0][0] + rr, P[0][1] + rr], fill=255)
                continue
            if closed:
                P = P + [P[0]]
            for a, b in zip(P, P[1:]):
                self.draw.line([a, b], fill=255, width=max(1, int(round(2 * r))))
            for p in P:
                self.draw.ellipse([p[0] - r, p[1] - r, p[0] + r, p[1] + r], fill=255)

    def paint(self, seed, soft, lit=False):
        """The picture in linear light, (px_h + 2 pad) by (px_w + 2 pad) texels."""
        H, W = self.mask.size[1], self.mask.size[0]
        m = np.asarray(self.mask, dtype=np.float64) / 255.0
        ys, xs = np.mgrid[0:H, 0:W].astype(np.float64)
        xm = (xs / SS - self.pad + 0.5 / SS) * self.w / self.px_w
        ym = (ys / SS - self.pad + 0.5 / SS) * self.h / self.px_h
        # The stone: broad clouds, finer mottling, a grain, a few pits.
        tone = 1.0 + 0.10 * (value_noise(xm, ym, 0.31, seed) - 0.5) + 0.06 * (value_noise(xm, ym, 0.07, seed + 1) - 0.5) \
            + 0.05 * (value_noise(xm, ym, 0.012, seed + 2) - 0.5)
        pits = value_noise(xm, ym, 0.006, seed + 3)
        tone *= 1.0 - 0.25 * np.clip((pits - 0.93) / 0.07, 0, 1)
        # The arris: a band a hand's breadth of a finger wide round the face, a little darker.
        edge = np.minimum(np.minimum(xm, self.w - xm), np.minimum(ym, self.h - ym))
        tone *= 1.0 - 0.10 * np.clip(1.0 - edge / 0.012, 0, 1)
        stone = linear(STONE)[None, None, :] * tone[:, :, None]
        # The groove: its walls are where the softened mask slopes; a wall facing the light is
        # lit, one turned from it in shade, the floor between dark.
        s = soft * self.sx
        b = blur(m, s)
        gy, gx = np.gradient(b)
        g = np.hypot(gx, gy)
        wall = np.clip(g * s * 2.5, 0.0, 1.0)
        facing = (gx * LIGHT[0] + gy * LIGHT[1]) / np.maximum(g, 1e-9)
        plain = stone * np.clip(0.30 + 0.26 * (wall * facing), 0.06, 1.0)[:, :, None]
        if lit:
            # Gold leaf laid in the same groove (2026-12-31, TB-222), lit as the plain groove is:
            # its floor a deep gold, the wall turned from the light brown in shade, the wall facing
            # it bright and at its brightest paler; a leaf's faint grain. So it reads as the same
            # cut letter gilded, not as a yellow letter laid on the stone. The stone round it
            # barely warmed. (Tried first: the groove filled with gold at 0.8 to 1.1 of GOLD and
            # the stone warmed round it, a sticker close to; then rubbed places, read as dirt; then
            # the light read over a softer groove, which made the letter look raised.)
            shade = wall * facing
            leaf = 1.0 + 0.06 * (value_noise(xm, ym, 0.005, seed + 5) - 0.5)
            gold = linear(GOLD)[None, None, :]
            pale = linear((255, 236, 170))[None, None, :]
            cut = gold * np.clip(0.42 + 0.55 * shade, 0.10, 1.0)[:, :, None] \
                + pale * (0.45 * np.clip(2.0 * shade - 1.0, 0.0, 1.0))[:, :, None]
            cut = cut * leaf[:, :, None]
            glow = blur(m, 2.2 * s)
            warm = np.array([1.03, 0.99, 0.90])[None, None, :]
            stone = stone * (1.0 + (warm - 1.0) * np.clip(1.6 * glow, 0, 1)[:, :, None])
        else:
            cut = plain
        pic = stone * (1.0 - m)[:, :, None] + cut * m[:, :, None]
        h, w = H // SS, W // SS
        return pic.reshape(h, SS, w, SS, 3).mean(axis=(1, 3))


def paths(strokes, n=48):
    """(points, closed, dot radius) for each stroke, in the glyph's units."""
    for s in strokes:
        kind = s[0]
        if kind == 'L':
            yield [(s[1], s[2]), (s[3], s[4])], False, 0
        elif kind == 'P':
            yield list(s[1]), False, 0
        elif kind == 'Q':
            yield list(s[1]), True, 0
        elif kind == 'E':
            cx, cy, rx, ry, a0, a1 = s[1:7]
            steps = max(4, int(n * abs(a1 - a0) / 360) + 1)
            pts = [(cx + rx * math.cos(math.radians(a0 + (a1 - a0) * k / steps)),
                    cy + ry * math.sin(math.radians(a0 + (a1 - a0) * k / steps))) for k in range(steps + 1)]
            yield pts, abs(a1 - a0) >= 360, 0
        elif kind == 'D':
            yield [(s[1], s[2])], False, s[3]


def plain(px_w, px_h, seed):
    """Plain stone for a model's edges and back."""
    f = Face(0.25 * px_w / 32, 0.25 * px_h / 32, px_w, px_h, pad=0)
    return f.paint(seed, 0.01)


# ------------------------------------------------------------------------------- layouts
GAP = 0.30                  # between two Baška letters, of the body
LINE_GAP = 0.8              # between two lines, of the body
GROOVE = 0.10               # a Baška groove's width, of the body (the sheet drew 0.085)


def split_lines(ws, nlines):
    """The letters in `nlines` lines of even width, as the tablet breaks them: every set of
    breaks is tried; the cost is the widest line, 1.5 bodies for a break inside a word and a
    tenth of the spread between the widest and the narrowest line; a number is never split from
    its dots (the sheet's layout)."""
    import itertools
    toks = [(k, t, wi) for wi, w in enumerate(ws) for k, t in w]
    pos = [0.0]
    for k, _, _ in toks:
        pos.append(pos[-1] + GLYPHS[k][0] + GAP)
    allowed = []
    for b in range(1, len(toks)):
        prev, nxt = toks[b - 1], toks[b]
        number = prev[2] == nxt[2] and any(k == 'dot' for k, _ in ws[prev[2]])
        if not number:
            allowed.append((b, prev[2] != nxt[2]))
    best = None
    for combo in itertools.combinations(allowed, nlines - 1):
        edges = [0] + [b for b, _ in combo] + [len(toks)]
        widths = [pos[j] - pos[i] - GAP for i, j in zip(edges, edges[1:])]
        cost = max(widths) + 1.5 * sum(1 for _, at_word in combo if not at_word) + 0.1 * (max(widths) - min(widths))
        if best is None or cost < best[0]:
            best = (cost, [b for b, _ in combo])
    lines, i = [], 0
    for j in best[1] + [len(toks)]:
        lines.append([(k, t) for k, t, _ in toks[i:j]])
        i = j
    return lines


def baska_face(face, ws, nlines, margin, justify=True):
    """A Baška text over the face (the sheet's layout): the body as large as the widest line and
    the lines allow, each line but the last stretched to the margins. Returns the body (m)."""
    lines = split_lines(ws, nlines)
    widths = [sum(GLYPHS[k][0] for k, _ in ln) + GAP * (len(ln) - 1) for ln in lines]
    titled = any(t for w in ws for _, t in w)
    body = min((face.w - 2 * margin) / max(widths),
               (face.h - 2 * margin) / (nlines + LINE_GAP * (nlines - 1) + (0.25 if titled else 0)))
    block = body * (nlines + LINE_GAP * (nlines - 1))
    top = (face.h - block) / 2 + (0.12 * body if titled else 0)
    for li, ln in enumerate(lines):
        natural = sum(GLYPHS[k][0] for k, _ in ln) + GAP * (len(ln) - 1)
        gap = GAP
        if justify and li < len(lines) - 1 and len(ln) > 1:
            gap = GAP + ((face.w - 2 * margin) / body - natural) / (len(ln) - 1)
        x = margin if justify else (face.w - natural * body) / 2
        y = top + li * body * (1 + LINE_GAP)
        for k, t in ln:
            gw = GLYPHS[k][0]
            face.strokes(GLYPHS[k][1], x, y, body, GROOVE * body)
            if t:
                face.strokes([TITLO], x, y, body, 0.82 * GROOVE * body, xscale=gw)
            x += (gw + gap) * body
    return body, lines


# The cloister's plaques: 0.85 m wide and 0.75 m high, 0.06 m proud, the letter 0.45 m from top
# to foot (the capitals' common height). The sheet's 0.60 m does not hold its widest letters at
# that height (Mislite is 0.75 m wide, seven more are over 0.60 m), so the plaque is widened and
# the letter kept.
PLAQUE = (0.85, 0.75, 0.06)
LETTER_M = 0.45
CAP_EM = 0.66               # the capitals' common height, of an em (Shafarik)


def plaque_face(c, px_w, px_h, masks, em_px):
    face = Face(PLAQUE[0], PLAQUE[1], px_w, px_h)
    im, ink, _ = masks[f'{ord(c):04x}']
    k = LETTER_M / (CAP_EM * em_px)                         # metres a mask pixel
    w, h = (ink[2] - ink[0]) * k, (ink[3] - ink[1]) * k
    face.paste(im, (PLAQUE[0] - w) / 2, (PLAQUE[1] - h) / 2, w, h)
    return face


# ------------------------------------------------------------------------------- geometry
def slab(w, h, d, yaw, at, faces, uv):
    """A stone w wide, h high and d deep in the model's units: in its own frame x 0..d (its
    front at x d), y -w/2..w/2, z 0..h, turned by `yaw` about z and moved to `at`. `faces` of
    front, back, top, bottom, left, right; `uv(face, s, t)` the atlas point of the face's
    corner (s 0..1 left to right as one looks at it, t 0..1 top to foot). Quads, each wound
    counter-clockwise seen from outside."""
    hw = w / 2
    corners = {
        # (s, t) -> point, for each face: bottom left, bottom right, top right, top left
        'front': [(d, -hw, 0), (d, hw, 0), (d, hw, h), (d, -hw, h)],
        'back': [(0, hw, 0), (0, -hw, 0), (0, -hw, h), (0, hw, h)],
        'top': [(d, -hw, h), (d, hw, h), (0, hw, h), (0, -hw, h)],
        'bottom': [(0, -hw, 0), (0, hw, 0), (d, hw, 0), (d, -hw, 0)],
        'left': [(0, -hw, 0), (d, -hw, 0), (d, -hw, h), (0, -hw, h)],
        'right': [(d, hw, 0), (0, hw, 0), (0, hw, h), (d, hw, h)],
    }
    c, s_ = math.cos(math.radians(yaw)), math.sin(math.radians(yaw))
    out = []
    for name in faces:
        pts = [(at[0] + x * c - y * s_, at[1] + x * s_ + y * c, at[2] + z) for x, y, z in corners[name]]
        uvs = [uv(name, a, b) for a, b in ((0, 1), (1, 1), (1, 0), (0, 0))]
        out.append((pts, uvs))
    return out


class Atlas:
    def __init__(self, side, seed):
        self.side = side
        self.lin = np.zeros((side, side, 3))
        self.lin[:] = plain(side, side, seed)

    def put(self, pic, x, y):
        h, w = pic.shape[:2]
        self.lin[y:y + h, x:x + w] = pic

    def rect(self, x, y, w, h):
        """uv(s, t) over the rectangle of texels."""
        return lambda s, t: ((x + s * w) / self.side, (y + t * h) / self.side)

    def png(self):
        rgb = srgb8(self.lin)
        raw = b''.join(b'\x00' + rgb[y].tobytes() for y in range(self.side))

        def chunk(tag, body):
            return struct.pack('>I', len(body)) + tag + body + struct.pack('>I', zlib.crc32(tag + body) & 0xFFFFFFFF)
        head = struct.pack('>IIBBBBB', self.side, self.side, 8, 2, 0, 0, 0)
        return b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', head) + chunk(b'IDAT', zlib.compress(raw, 9)) + chunk(b'IEND', b'')


def glb(key, quads, image):
    """The model as the pipeline writes one (blender-scenery.py `glb`): one mesh, one material,
    metres in glTF's axes (+Y up, the front +Z), one-sided."""
    pos, nrm, tex, idx = [], [], [], []
    for pts, uvs in quads:
        p = [np.array(q, dtype=np.float64) for q in pts]
        n = np.cross(p[1] - p[0], p[2] - p[0])
        n /= np.linalg.norm(n)
        base = len(pos)
        for q, t in zip(p, uvs):
            pos.append((q[1] / U, q[2] / U, q[0] / U))
            nrm.append((n[1], n[2], n[0]))
            tex.append(t)
        idx += [base, base + 1, base + 2, base, base + 2, base + 3]

    def pad(b, fill):
        return b + fill * ((4 - len(b) % 4) % 4)
    P = np.array(pos, dtype='<f4')
    N = np.array(nrm, dtype='<f4')
    T = np.array(tex, dtype='<f4')
    I = np.array(idx, dtype='<u2')
    chunks = [P.tobytes(), N.tobytes(), T.tobytes(), pad(I.tobytes(), b'\x00'), pad(image, b'\x00')]
    views, at = [], 0
    for c in chunks:
        views.append({'buffer': 0, 'byteOffset': at, 'byteLength': len(c)})
        at += len(c)
    views[3]['byteLength'] = I.nbytes
    views[4]['byteLength'] = len(image)
    for v, target in zip(views[:4], (34962, 34962, 34962, 34963)):
        v['target'] = target
    doc = {
        'asset': {'version': '2.0', 'generator': 'gamengine scripts/art/glagolitic/stones.py'},
        'scene': 0, 'scenes': [{'nodes': [0]}], 'nodes': [{'mesh': 0, 'name': key}],
        'meshes': [{'name': key, 'primitives': [{'attributes': {'POSITION': 0, 'NORMAL': 1, 'TEXCOORD_0': 2},
                                                  'indices': 3, 'material': 0}]}],
        'materials': [{'name': key, 'doubleSided': False,
                       'pbrMetallicRoughness': {'baseColorTexture': {'index': 0}, 'metallicFactor': 0.0,
                                                'roughnessFactor': 1.0}}],
        'textures': [{'source': 0, 'sampler': 0}],
        'samplers': [{'magFilter': 9729, 'minFilter': 9987, 'wrapS': 33071, 'wrapT': 33071}],
        'images': [{'bufferView': 4, 'mimeType': 'image/png'}],
        'accessors': [
            {'bufferView': 0, 'componentType': 5126, 'count': len(pos), 'type': 'VEC3',
             'min': [float(x) for x in P.min(axis=0)], 'max': [float(x) for x in P.max(axis=0)]},
            {'bufferView': 1, 'componentType': 5126, 'count': len(pos), 'type': 'VEC3'},
            {'bufferView': 2, 'componentType': 5126, 'count': len(pos), 'type': 'VEC2'},
            {'bufferView': 3, 'componentType': 5123, 'count': int(I.size), 'type': 'SCALAR'},
        ],
        'bufferViews': views,
        'buffers': [{'byteLength': at}],
    }
    js = pad(json.dumps(doc, separators=(',', ':'), sort_keys=True).encode(), b' ')
    body = b''.join(chunks)
    return (struct.pack('<III', 0x46546C67, 2, 12 + 8 + len(js) + 8 + len(body))
            + struct.pack('<II', len(js), 0x4E4F534A) + js + struct.pack('<II', len(body), 0x004E4942) + body)


def seed_of(key):
    return zlib.crc32(key.encode())


# ------------------------------------------------------------------------------- the stones
def plaque_place(n):
    """The n-th letter's (1 to 32) plaque: its letter, where its origin is in the piece (the
    pier's face under the plaque's middle, its foot 2.0 m over the walk's floor less half its
    height) and its yaw."""
    c, (px, py), arcade = CLOISTER[n - 1]
    yaw, (dx, dy) = ARCADE[arcade]
    return c, (px + dx, py + dy, 64.0 - PLAQUE[1] * U / 2), yaw


def single(key, n, masks, em_px, lit=False):
    """One lit letter's plaque, on its wall (mount wall): a 128 atlas, the face 112 by 99 texels
    (7.6 mm a texel)."""
    c, _, _ = plaque_place(n)
    # (A lit one is its plain twin's stone, grain for grain: they are swapped in place.)
    seed = seed_of(key.removesuffix('_lit'))
    a = Atlas(128, seed)
    face = plaque_face(c, 112, 99, masks, em_px)
    a.put(face.paint(seed, 0.010, lit), 0, 0)
    front = a.rect(3, 3, 112, 99)
    edge = a.rect(4, 110, 118, 14)
    # (A lit one is its plain twin's shape to the unit: the condition draws one or the other in
    # the same place, and nothing may move when one becomes the other. The first form stood 3 mm
    # prouder, to be drawn over the plain one.)
    w, h, d = (v * U for v in PLAQUE)
    quads = slab(w, h, d, 0.0, (0.0, 0.0, 0.0), ['front', 'top', 'bottom', 'left', 'right'],
                 lambda f, s, t: front(s, t) if f == 'front' else edge(s, t))
    return glb(key, quads, a.png())


def group(key, numbers, origin, masks, em_px):
    """Neighbouring piers' plaques in one model (mount ground, its origin at the plaques' foot
    in the garth): a 256 atlas, the faces in cells of 85 texels (a 3 by 3 grid; 2 by 2 and
    larger for four)."""
    numbers = list(numbers)
    seed = seed_of(key)
    a = Atlas(256, seed)
    cols = 2 if len(numbers) <= 4 else 3
    cell = 256 // cols
    px_w = cell - 8
    px_h = int(round(px_w * PLAQUE[1] / PLAQUE[0]))
    w, h, d = (v * U for v in PLAQUE)
    quads = []
    for i, n in enumerate(numbers):
        c, at, yaw = plaque_place(n)
        x, y = (i % cols) * cell, (i // cols) * cell
        face = plaque_face(c, px_w, px_h, masks, em_px)
        a.put(face.paint(seed + n, 0.010), x, y)
        front = a.rect(x + 3, y + 3, px_w, px_h)
        edge = a.rect(x + 4, y + px_h + 8, px_w - 2, max(2, cell - px_h - 12))
        quads += slab(w, h, d, yaw, (at[0] - origin[0], at[1] - origin[1], 0.0),
                      ['front', 'top', 'bottom', 'left', 'right'],
                      lambda f, s, t, front=front, edge=edge: front(s, t) if f == 'front' else edge(s, t))
    return glb(key, quads, a.png())


def lintel(masks, em_px):
    """Over the church's west door (mount wall): 5.00 by 0.60 m, 0.04 m proud; *iskoni bě
    slovo* in the round hand, as large as 0.40 m of margin across and 0.24 m up and down allow
    (the sheet's layout). A 256 atlas: the face in three strips of 224 by 81 texels (7.4 mm)."""
    key = 'glag_lintel'
    seed = seed_of(key)
    W, H, D = 5.0, 0.60, 0.04
    face = Face(W, H, 672, 81, pad=2)
    im, ink, adv = masks['lintel']
    body = (ink[3] - ink[1]) / em_px
    font_m = min((W - 0.40) / (adv / em_px), (H - 0.24) / body)
    k = font_m / em_px
    left = (W - adv * k) / 2 + ink[0] * k
    face.paste(im, left, (H - body * font_m) / 2, (ink[2] - ink[0]) * k, (ink[3] - ink[1]) * k)
    pic = face.paint(seed, 0.008)
    a = Atlas(256, seed)
    strips = []
    for j in range(3):
        a.put(pic[:, j * 224:j * 224 + 228], 0, j * 85)
        strips.append(a.rect(2, j * 85 + 2, 224, 81))
    edge = a.rect(232, 4, 20, 248)
    quads = []
    for j in range(3):
        # Each strip a quad of its own, the lintel's front cut in three along its length.
        y0, y1 = -W * U / 2 + j * W * U / 3, -W * U / 2 + (j + 1) * W * U / 3
        quads += slab((y1 - y0), H * U, D * U, 0.0, (0.0, (y0 + y1) / 2, 0.0), ['front'],
                      lambda f, s, t, st=strips[j]: st(s, t))
    quads += slab(W * U, H * U, D * U, 0.0, (0.0, 0.0, 0.0), ['top', 'bottom', 'left', 'right'],
                  lambda f, s, t: edge(s, t))
    print(f'stones: {key}: letters {body * font_m * 100:.1f} cm from the highest to the lowest point')
    return glb(key, quads, a.png())


# The slab and the altar's front, one model (mount ground) whose origin is on the dais between
# them: the slab x 2240..2242.56, y 32..96 and the altar's front x 2526.72..2528, y -32..32,
# both z 24..56 in the church's units.
CHURCH_ORIGIN = (2384.0, 32.0, 24.0)


def slab_altar():
    """The slab (2.00 by 1.00 by 0.08 m, standing at the dais's edge, its back plain) and the
    altar's front (2.00 m wide, 0.04 m proud of the altar's block): a hero's 512 atlas, each face
    496 by 248 texels (4.0 mm a texel). The Baška hand, four lines, 0.12 m of margin.

    The altar's cloth hangs to the nave (the church's mends): its front, 0.9 m wide, down the
    altar's west face to 0.72 m under its top, where the curse is cut. The front stands over
    the cloth's drape and its top 1.6 cm over the altar's, so that the drape's fold is behind
    it: the cloth is seen on the altar's top, the curse whole."""
    key = 'glag_slab_altar'
    seed = seed_of(key)
    a = Atlas(512, seed)
    out = []
    quads = []
    for j, (name, ws, x0, y_mid, d, high, faces) in enumerate((
            ('slab', SLAB, 2242.56, 64.0, 2.56, 1.0, ['front', 'back', 'top', 'left', 'right']),
            ('altar', CURSE, 2528.0, 0.0, 1.28, 1.016, ['front', 'top', 'left', 'right']))):
        face = Face(2.0, high, 496, 248)
        body, lines = baska_face(face, ws, 4, 0.12)
        out.append(f'{name}: body {body * 100:.1f} cm, groove {GROOVE * body * 1000:.1f} mm; lines '
                   + ' / '.join(''.join(chr(LETTER[k]) for k, _ in ln) for ln in lines))
        a.put(face.paint(seed + j, 0.3 * GROOVE * body), 0, j * 254)
        front = a.rect(3, j * 254 + 3, 496, 248)
        edge = a.rect(504, j * 254 + 4, 6, 246)
        at = (x0 - CHURCH_ORIGIN[0], y_mid - CHURCH_ORIGIN[1], 0.0)
        quads += slab(2.0 * U, high * U, d, 180.0, at, faces,
                      lambda f, s, t, front=front, edge=edge: front(s, t) if f == 'front' else edge(s, t))
    for line in out:
        print(f'stones: {key}: {line}')
    return glb(key, quads, a.png())


def year():
    """Over the bell tower's west door (mount wall): 2.00 by 0.80 m, 0.06 m proud; the date in
    the Baška hand, one line, 0.18 m of margin, centred. A 256 atlas, the face 248 by 99 texels
    (8.1 mm)."""
    key = 'glag_year'
    seed = seed_of(key)
    a = Atlas(256, seed)
    face = Face(2.0, 0.8, 248, 99)
    body, _ = baska_face(face, YEAR, 1, 0.18, justify=False)
    a.put(face.paint(seed, 0.3 * GROOVE * body), 0, 0)
    front = a.rect(3, 3, 248, 99)
    edge = a.rect(4, 112, 248, 140)
    quads = slab(2.0 * U, 0.8 * U, 0.06 * U, 0.0, (0.0, 0.0, 0.0), ['front', 'top', 'bottom', 'left', 'right'],
                 lambda f, s, t: front(s, t) if f == 'front' else edge(s, t))
    print(f'stones: {key}: body {body * 100:.1f} cm, groove {GROOVE * body * 1000:.1f} mm')
    return glb(key, quads, a.png())


def models(lit_only=False):
    """Every stone's key and file (`lit_only`: the six lit letters alone)."""
    em_px, masks = round_masks()
    out = {}
    for n, name in enumerate(LIT, start=1):
        if not lit_only:
            out[f'glag_{name}'] = single(f'glag_{name}', n, masks, em_px)
        out[f'glag_{name}_lit'] = single(f'glag_{name}_lit', n, masks, em_px, lit=True)
    if lit_only:
        return out
    for key, (numbers, origin) in GROUPS.items():
        out[key] = group(key, numbers, origin, masks, em_px)
    out['glag_lintel'] = lintel(masks, em_px)
    out['glag_slab_altar'] = slab_altar()
    out['glag_year'] = year()
    return out


def main():
    args = sys.argv[1:]
    if args[:1] == ['--round']:
        return make_round(args[1])
    said = check_texts()
    if args == ['--check']:
        print('\n'.join(said))
        return
    lit = args[:1] == ['--lit']
    out = args[1] if lit else OUT
    os.makedirs(out, exist_ok=True)
    for key, data in models(lit).items():
        with open(os.path.join(out, key + '.glb'), 'wb') as f:
            f.write(data)
        print(f'stones: {key}.glb {len(data)} bytes')


if __name__ == '__main__':
    main()
