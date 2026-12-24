#!/usr/bin/env python3
"""The world's tiles, made from their sources (docs/CONTENT.md 7.7, docs/LOOK.md 15).

Each tile is one row of TILES below: its name (15 characters at most: a BSP texture name),
its span (the world units one repeat covers, which is also the pixel size of its stand-in in
base.wad), where it comes from, and the recipe that makes its 512x512 picture from the
archives in the art cache (scripts/art/sources.toml). The pictures are committed
(assets/textures/src/<name>.png) with assets/textures/textures.toml, which this script
writes: `gm-tools art build` makes the pack from them and `gm-tools wad make` the stand-ins,
so nobody needs the archives to build the game.

    scripts/art/textures.py [--cache DIR] [--out DIR] [--verify] [--sheet FILE] [NAME...]

--verify makes every tile again and compares its pixels with the committed picture's
(pixels, not file bytes: a PNG's bytes depend on the zlib that wrote it).
Run it through scripts/art/build.py textures, which gives it the pinned Pillow.
"""
import argparse
import hashlib
import os
import sys

from PIL import Image, ImageChops, ImageDraw, ImageEnhance, ImageFilter, ImageOps

SIDE = 512
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))

VILLAGE = "quaternius-medieval-village"
VILLAGE_DIR = "unpacked/Medieval Village MegaKit[Standard]/Textures"
SOURCES = {
    "village": "Medieval Village MegaKit (Standard), by Quaternius",
    "ph_dirt": "Dirt Floor, by eye-candy.xyz (Poly Haven)",
    "ph_metal": "Rusty Metal 02, by Rob Tuytel (Poly Haven)",
    "ours": "Drawn by scripts/art/textures.py, by the game's authors",
}

CACHE = ""


def village(name):
    """A base-colour sheet of the village kit, 2048 a side."""
    path = os.path.join(CACHE, VILLAGE, VILLAGE_DIR, f"T_{name}_BaseColor.png")
    return Image.open(path).convert("RGB")


def polyhaven(name):
    """A 1k diffuse photograph of Poly Haven's."""
    path = os.path.join(CACHE, f"polyhaven-{name.replace('_', '-')}", f"{name}_diff_1k.jpg")
    return Image.open(path).convert("RGB")


def fit(im, side=SIDE):
    return im.resize((side, side), Image.LANCZOS)


def wrap3(im):
    """The picture nine times, so a filter run over the middle one wraps at its edges."""
    w, h = im.size
    big = Image.new("RGB", (w * 3, h * 3))
    for i in range(3):
        for j in range(3):
            big.paste(im, (i * w, j * h))
    return big


def wrapped(im, op, pad=32):
    """`op` over the picture as if it tiled."""
    w, h = im.size
    big = wrap3(im).crop((w - pad, h - pad, 2 * w + pad, 2 * h + pad))
    return op(big).crop((pad, pad, w + pad, h + pad))


def blur(im, radius):
    return wrapped(im, lambda b: b.filter(ImageFilter.GaussianBlur(radius)), pad=int(radius * 3) + 2)


def grade(im, mul=(1.0, 1.0, 1.0), bright=1.0, sat=1.0, contrast=1.0):
    """Multiply the channels, then saturation and contrast about the picture's own mean."""
    r, g, b = im.split()
    r = r.point(lambda v: min(255, int(v * mul[0] * bright + 0.5)))
    g = g.point(lambda v: min(255, int(v * mul[1] * bright + 0.5)))
    b = b.point(lambda v: min(255, int(v * mul[2] * bright + 0.5)))
    im = Image.merge("RGB", (r, g, b))
    if sat != 1.0:
        im = ImageEnhance.Color(im).enhance(sat)
    if contrast != 1.0:
        im = ImageEnhance.Contrast(im).enhance(contrast)
    return im


def flatten(im, radius, keep=0.0):
    """Take out the low frequencies: a tile that repeats without blotches across a square.
    `keep` leaves that share of them in."""
    low = blur(im, radius)
    mean = low.resize((1, 1), Image.BOX).resize(im.size)
    flat = ImageChops.add(ImageChops.subtract(im, low, 1.0, 128), mean, 1.0, -128)
    return Image.blend(flat, im, keep) if keep else flat


def paint(im):
    """A photograph made to sit beside painted tiles: shapes kept, grain gone, colour fuller."""

    def op(c):
        c = c.filter(ImageFilter.MedianFilter(7)).filter(ImageFilter.ModeFilter(5))
        return c.filter(ImageFilter.UnsharpMask(radius=3, percent=90, threshold=2))

    c = wrapped(im, op, pad=16)
    return ImageEnhance.Contrast(ImageEnhance.Color(c).enhance(1.30)).enhance(1.10)


def seam_v(im, band):
    """A strip that tiles along x made to tile along y too: its top band cross-faded into
    what lies under its bottom edge."""
    w, h = im.size
    body = im.crop((0, 0, w, h - band))
    tail = im.crop((0, h - band, w, h))
    mask = Image.new("L", (w, band))
    ImageDraw.Draw(mask).rectangle([0, 0, w, band], fill=0)
    for y in range(band):
        ImageDraw.Draw(mask).line([(0, y), (w, y)], fill=255 * y // (band - 1))
    top = body.crop((0, 0, w, band))
    body.paste(Image.composite(top, tail, mask), (0, 0))
    return body


def rng(seed):
    """Numbers that are the same on every machine."""
    state = [seed * 2654435761 % 2**32 or 1]

    def nxt():
        x = state[0]
        x ^= (x << 13) & 0xFFFFFFFF
        x ^= x >> 17
        x ^= (x << 5) & 0xFFFFFFFF
        state[0] = x
        return x / 2**32

    return nxt


def speckle(seed, side=SIDE, cell=4):
    """Tiling grey noise: random cells, softened."""
    n = side // cell
    r = rng(seed)
    small = Image.new("L", (n, n))
    small.putdata([int(r() * 255) for _ in range(n * n)])
    big = small.resize((side, side), Image.BICUBIC).convert("RGB")
    return blur(big, cell * 0.75).convert("L")


def overlay(im, grey, amount):
    """Lighten and darken by a grey picture about its middle."""
    g = grey.point(lambda v: int(128 + (v - 128) * amount))
    return ImageChops.add(ImageChops.subtract(im, Image.merge("RGB", [g.point(lambda v: max(0, 128 - v))] * 3)),
                          Image.merge("RGB", [g.point(lambda v: max(0, v - 128))] * 3))


# --- the kit's sheets, cut ---------------------------------------------------------------

def wood_strip(top, bottom):
    """A strip of the kit's wood sheet (it tiles along x), as a square that tiles both ways."""
    sheet = village("WoodTrim")
    strip = sheet.crop((0, top, 2048, bottom))
    strip = seam_v(strip, (bottom - top) // 6)
    return fit(strip)


def planks():
    """Four boards a tile, cut from the kit's grain: a joint between each, each board its
    own shade."""
    grain = wood_strip(8, 600)
    # The kit's grain is drawn for a beam seen close: on a fence across a yard it flickers.
    grain = grade(Image.blend(grain, blur(grain, 5), 0.6), sat=0.85)
    r = rng(71)
    out = Image.new("RGB", (SIDE, SIDE))
    board = SIDE // 4
    for k in range(4):
        piece = ImageChops.offset(grain, int(r() * SIDE), 0).crop((0, k * board, SIDE, (k + 1) * board))
        out.paste(grade(piece, bright=0.88 + 0.2 * r()), (0, k * board))
    joint = Image.new("L", (SIDE, SIDE), 0)
    d = ImageDraw.Draw(joint)
    for k in range(5):
        d.rectangle([0, k * board - 3, SIDE, k * board + 2], fill=255)
    for k in range(4):
        x = int(r() * SIDE)
        d.rectangle([x - 2, k * board, x + 1, (k + 1) * board], fill=255)
    return Image.composite(grade(out, bright=0.45), out, joint.filter(ImageFilter.GaussianBlur(1.5)))


def dark_wood():
    return wood_strip(660, 1240)


def rock_rows():
    """The rock courses at the foot of the kit's trim sheet."""
    sheet = village("RockTrim")
    return fit(seam_v(sheet.crop((0, 1230, 2048, 2040)), 120))


def dressed_band():
    """The grey dressed band of the trim sheet: a coping, a sill."""
    sheet = village("RockTrim")
    return flatten(fit(seam_v(sheet.crop((0, 700, 2048, 1160)), 70)), 60, keep=0.3)


# --- recipes -----------------------------------------------------------------------------

def cobble():
    return fit(village("UnevenBrick"))


def cobble_worn():
    return grade(flatten(fit(village("UnevenBrick")), 70, keep=0.35), (1.04, 1.02, 0.97), 1.06, sat=0.8, contrast=0.72)


def paving():
    return grade(flatten(fit(village("Brick")), 90, keep=0.4), (1.02, 1.0, 0.96), 1.04, sat=0.85, contrast=0.8)


def market_tile():
    """Four pavers of the kit's stone in a pale joint."""
    stone = grade(flatten(fit(village("Plaster")), 80, keep=0.5), (0.95, 0.88, 0.78), 0.95)
    stone = overlay(stone, speckle(11, cell=8), 0.1)
    joint = Image.new("L", (SIDE, SIDE), 0)
    d = ImageDraw.Draw(joint)
    half = SIDE // 2
    for k in (0, half, SIDE):
        d.rectangle([k - 5, 0, k + 4, SIDE], fill=255)
        d.rectangle([0, k - 5, SIDE, k + 4], fill=255)
    soft = joint.filter(ImageFilter.GaussianBlur(2.5))
    dark = grade(stone, bright=0.55)
    out = Image.composite(dark, stone, soft)
    lip = ImageChops.offset(joint, 6, 6).filter(ImageFilter.GaussianBlur(3))
    return Image.composite(grade(out, bright=1.12), out, ImageChops.subtract(lip, soft))


def ground(mul, bright, keep, sat, contrast=1.0):
    return grade(paint(flatten(fit(polyhaven("dirt_floor")), 90, keep=keep)), mul, bright, sat=sat, contrast=contrast)


def yard_sand():
    return ground((1.00, 0.97, 0.88), 1.28, 0.1, 0.45, 0.8)


def dirt():
    return ground((0.92, 0.85, 0.74), 0.98, 0.08, 0.42, 0.62)


def sand():
    return ground((1.04, 0.96, 0.80), 1.16, 0.1, 0.55, 0.85)


def plaster_warm():
    return grade(fit(village("Plaster")), (1.03, 1.0, 0.94), 1.02, sat=0.85)


def plaster_pale():
    return grade(fit(village("Plaster")), (0.98, 0.98, 0.98), 1.08, sat=0.6)


def timber_wall():
    """A half-timbered panel: the kit's dark wood over its plaster, one panel a tile."""
    plaster = plaster_warm()
    beam = grade(dark_wood(), bright=0.62)
    mask = Image.new("L", (SIDE, SIDE), 0)
    d = ImageDraw.Draw(mask)
    t = SIDE // 12
    d.rectangle([0, 0, SIDE, t // 2], fill=255)
    d.rectangle([0, SIDE - t // 2, SIDE, SIDE], fill=255)
    d.rectangle([0, 0, t // 2, SIDE], fill=255)
    d.rectangle([SIDE - t // 2, 0, SIDE, SIDE], fill=255)
    d.rectangle([0, SIDE // 2 - t // 2, SIDE, SIDE // 2 + t // 2], fill=255)
    d.line([(0, SIDE // 2), (SIDE // 2, 0)], fill=255, width=t)
    d.line([(SIDE // 2, SIDE), (SIDE, SIDE // 2)], fill=255, width=t)
    shade = ImageOps.invert(mask.filter(ImageFilter.GaussianBlur(SIDE / 40))).point(lambda v: 165 + v * 90 // 255)
    out = ImageChops.multiply(plaster, Image.merge("RGB", [shade] * 3))
    out.paste(beam, (0, 0), mask.filter(ImageFilter.GaussianBlur(1.2)))
    return out


def stone_wall():
    return fit(village("Brick"))


def stone_trim():
    return dressed_band()


def brick_red():
    return grade(fit(village("RedBrick")), (0.96, 0.94, 0.94), 0.94, sat=0.8)


def roof_tile():
    return fit(village("RoundTiles"))


def roof_slate():
    grey = ImageOps.grayscale(fit(village("RoundTiles"))).convert("RGB")
    return grade(grey, (0.78, 0.86, 1.0), 0.80, contrast=1.1)


def wood_plank():
    return planks()


def wood_dark():
    return grade(dark_wood(), bright=0.72)


def soot_stone():
    return grade(fit(village("Brick")), (0.52, 0.48, 0.46), 0.9, sat=0.6)


def coals():
    """Embers: dark lumps with fire in the gaps between them."""
    lumps = speckle(31, cell=16).point(lambda v: 255 if v > 108 else 0).filter(ImageFilter.GaussianBlur(3))
    glow = speckle(32, cell=64)
    fire = Image.merge("RGB", [glow.point(lambda v: min(255, 140 + v // 2)), glow.point(lambda v: 24 + v // 4), glow.point(lambda v: v // 16)])
    rock = overlay(Image.new("RGB", (SIDE, SIDE), (34, 26, 24)), speckle(33, cell=8), 0.5)
    return Image.composite(rock, fire, lumps)


def metal_iron():
    return grade(paint(flatten(fit(polyhaven("rusty_metal_02")), 80, keep=0.2)), (0.46, 0.47, 0.52), 0.74, sat=0.3, contrast=0.8)


def cloth(colour):
    """A woven cloth: threads both ways, a little uneven."""
    base = Image.new("RGB", (SIDE, SIDE), colour)
    weave = Image.new("L", (SIDE, SIDE), 128)
    d = ImageDraw.Draw(weave)
    for k in range(0, SIDE, 8):
        d.line([(k, 0), (k, SIDE)], fill=96, width=2)
        d.line([(0, k + 4), (SIDE, k + 4)], fill=160, width=2)
    weave = blur(weave.convert("RGB"), 1.2).convert("L")
    out = overlay(base, weave, 0.55)
    return overlay(out, speckle(41, cell=64), 0.35)


def cloth_red():
    return cloth((150, 34, 30))


def cloth_blue():
    return cloth((38, 62, 128))


def cloth_cream():
    return cloth((214, 196, 158))


def light_panel():
    """What glows: panes of warm glass in dark leading."""
    glass = overlay(Image.new("RGB", (SIDE, SIDE), (255, 214, 140)), speckle(51, cell=64), 0.5)
    lead = Image.new("L", (SIDE, SIDE), 0)
    d = ImageDraw.Draw(lead)
    for k in (0, SIDE // 2, SIDE):
        d.rectangle([k - 10, 0, k + 9, SIDE], fill=255)
        d.rectangle([0, k - 10, SIDE, k + 9], fill=255)
    return Image.composite(Image.new("RGB", (SIDE, SIDE), (58, 44, 32)), glass, lead.filter(ImageFilter.GaussianBlur(2)))


def dng_wall():
    """Rough rock: the kit's big courses, cooled."""
    return grade(rock_rows(), (0.80, 0.82, 0.92), 0.92, sat=0.6)


def dng_wall_damp():
    return grade(rock_rows(), (0.40, 0.50, 0.46), 0.80, sat=0.7)


def dng_block():
    return grade(fit(village("Brick")), (0.82, 0.84, 0.92), 0.84, sat=0.7)


def dng_ashlar():
    return grade(flatten(fit(village("Brick")), 90, keep=0.5), (0.96, 0.98, 1.04), 1.04, sat=0.5, contrast=0.85)


def dng_floor():
    """Worn flagstones: the kit's uneven stones, dulled and cooled."""
    return grade(flatten(fit(village("UnevenBrick")), 70, keep=0.3), (0.70, 0.71, 0.78), 0.84, sat=0.45, contrast=0.8)


def dng_trim():
    return grade(dressed_band(), (0.52, 0.52, 0.58), 0.9)


def dng_pillar():
    return grade(fit(village("Brick")).transpose(Image.ROTATE_90), (0.66, 0.67, 0.76), 0.86, sat=0.6)


def rune_stone():
    """The cracked, glowing ground round the Warden's dais: dark stone with fire in its cracks."""
    stone = grade(flatten(fit(village("UnevenBrick")), 70, keep=0.3), (0.40, 0.34, 0.36), 0.80, sat=0.5)
    grey = ImageOps.grayscale(fit(village("UnevenBrick")))
    # The kit paints its joints darker than its stones: the joints are where the fire is.
    joints = wrapped(grey.convert("RGB"), lambda b: b.filter(ImageFilter.GaussianBlur(3)), pad=12).convert("L")
    gaps = joints.point(lambda v: 255 if v < 112 else 0)
    # Only the middle of a joint burns, and not every joint: thin lines, here and there.
    thin = gaps.filter(ImageFilter.MinFilter(5)).filter(ImageFilter.MaxFilter(3))
    where = speckle(62, cell=128).point(lambda v: 255 if v > 96 else 0).filter(ImageFilter.GaussianBlur(12))
    cracks = ImageChops.multiply(thin, where).filter(ImageFilter.GaussianBlur(1.4))
    heat = speckle(61, cell=128)
    fire = Image.merge("RGB", [heat.point(lambda v: min(255, 170 + v // 2)), heat.point(lambda v: 50 + v // 3), heat.point(lambda v: 6 + v // 12)])
    halo = cracks.filter(ImageFilter.GaussianBlur(6)).point(lambda v: v // 3)
    out = Image.composite(fire, stone, cracks)
    return ImageChops.add(out, Image.merge("RGB", [halo, halo.point(lambda v: v // 3), halo.point(lambda v: 0)]))


def altar_stone():
    """Pale dressed stone with a carved band across it."""
    stone = grade(flatten(fit(village("Brick")), 90, keep=0.4), (1.0, 1.0, 1.04), 1.10, sat=0.4, contrast=0.8)
    band = Image.new("L", (SIDE, SIDE), 0)
    d = ImageDraw.Draw(band)
    y = SIDE // 2
    d.rectangle([0, y - 44, SIDE, y - 36], fill=255)
    d.rectangle([0, y + 36, SIDE, y + 44], fill=255)
    for x in range(0, SIDE, 64):
        d.polygon([(x + 8, y), (x + 32, y - 24), (x + 56, y), (x + 32, y + 24)], outline=255)
        d.polygon([(x + 9, y), (x + 32, y - 23), (x + 55, y), (x + 32, y + 23)], outline=255)
    cut = band.filter(ImageFilter.GaussianBlur(1.5))
    lit = ImageChops.offset(band, 3, 3).filter(ImageFilter.GaussianBlur(2))
    out = Image.composite(grade(stone, bright=0.6), stone, cut)
    return Image.composite(grade(out, bright=1.12), out, ImageChops.subtract(lit, cut))


def grass():
    """Rough grass: short blades leaning every way, painted over dark earth in tufts."""
    base = overlay(Image.new("RGB", (SIDE, SIDE), (74, 80, 44)), speckle(81, cell=64), 0.5)
    r = rng(82)
    for tone, count in (((58, 66, 36), 1500), ((92, 100, 52), 1700), ((120, 124, 66), 700)):
        layer = Image.new("RGB", (SIDE, SIDE), (0, 0, 0))
        mask = Image.new("L", (SIDE, SIDE), 0)
        inks, marks = ImageDraw.Draw(layer), ImageDraw.Draw(mask)
        for _ in range(count):
            x, y = r() * SIDE, r() * SIDE
            dx, dy = (r() - 0.5) * 22, -(8 + r() * 14)
            shade = 0.85 + 0.3 * r()
            ink = tuple(min(255, int(c * shade)) for c in tone)
            # Drawn at its place and one tile over each way, so that it wraps.
            for ox in (-SIDE, 0, SIDE):
                for oy in (-SIDE, 0, SIDE):
                    line = [(x + ox, y + oy), (x + dx + ox, y + dy + oy)]
                    inks.line(line, fill=ink, width=5)
                    marks.line(line, fill=255, width=3)
        base = Image.composite(layer, base, blur(mask.convert("RGB"), 0.8).convert("L"))
    return base


# name, span, source key, what of the source, recipe
TILES = [
    ("cobble", 128, "village", "T_UnevenBrick", cobble),
    ("cobble_worn", 128, "village", "T_UnevenBrick, flattened", cobble_worn),
    ("paving", 192, "village", "T_Brick, flattened", paving),
    ("market_tile", 128, "village", "T_Plaster, cut into pavers", market_tile),
    ("yard_sand", 256, "ph_dirt", "dirt_floor, painted, pale", yard_sand),
    ("dirt", 256, "ph_dirt", "dirt_floor, painted", dirt),
    ("sand", 256, "ph_dirt", "dirt_floor, painted, warm", sand),
    ("plaster_warm", 256, "village", "T_Plaster", plaster_warm),
    ("plaster_pale", 256, "village", "T_Plaster, paler", plaster_pale),
    ("timber_wall", 128, "village", "T_WoodTrim beams over T_Plaster", timber_wall),
    ("stone_wall", 192, "village", "T_Brick", stone_wall),
    ("stone_trim", 128, "village", "T_RockTrim, the dressed band", stone_trim),
    ("brick_red", 192, "village", "T_RedBrick, a little duller", brick_red),
    ("roof_tile", 192, "village", "T_RoundTiles", roof_tile),
    ("roof_slate", 192, "village", "T_RoundTiles, greyed", roof_slate),
    ("wood_plank", 128, "village", "T_WoodTrim, the grain cut into four boards", wood_plank),
    ("wood_dark", 128, "village", "T_WoodTrim, the dark strip", wood_dark),
    ("soot_stone", 128, "village", "T_Brick, sooted", soot_stone),
    ("coals", 64, "ours", "drawn by the script", coals),
    ("metal_iron", 64, "ph_metal", "rusty_metal_02, painted, dark", metal_iron),
    ("cloth_red", 64, "ours", "drawn by the script", cloth_red),
    ("cloth_blue", 64, "ours", "drawn by the script", cloth_blue),
    ("cloth_cream", 64, "ours", "drawn by the script", cloth_cream),
    ("light_panel", 64, "ours", "drawn by the script", light_panel),
    ("dng_wall", 192, "village", "T_RockTrim, the rock courses, cooled", dng_wall),
    ("dng_wall_damp", 192, "village", "T_RockTrim, the rock courses, dark and green", dng_wall_damp),
    ("dng_block", 192, "village", "T_Brick, cooled", dng_block),
    ("dng_ashlar", 192, "village", "T_Brick, pale", dng_ashlar),
    ("dng_floor", 192, "village", "T_UnevenBrick, dulled", dng_floor),
    ("dng_trim", 128, "village", "T_RockTrim, the dressed band, dark", dng_trim),
    ("dng_pillar", 128, "village", "T_Brick on end, dark", dng_pillar),
    ("rune_stone", 128, "village", "T_UnevenBrick, dark, fire drawn in its joints", rune_stone),
    ("altar_stone", 128, "village", "T_Brick, pale, a band drawn across it", altar_stone),
    ("grass", 256, "ours", "drawn by the script", grass),
]

# The names the maps used before there were tiles, and what each wears now. The stand-in
# wad carries them too, so a map that still says `wall_brick` compiles and is dressed.
ALIASES = [
    ("floor_stone", "paving"),
    ("wall_brick", "brick_red"),
    ("ceil_plaster", "plaster_pale"),
    ("ramp_wood", "wood_plank"),
    ("trim_dark", "wood_dark"),
    ("metal_panel", "metal_iron"),
    ("plaster_wall", "plaster_warm"),
    ("dungeon_wall", "dng_wall"),
    ("dungeon_floor", "dng_floor"),
]


def pixels_sha256(im):
    return hashlib.sha256(im.convert("RGB").tobytes()).hexdigest()


def toml_text(rows):
    out = [
        "# The world's tiles (docs/CONTENT.md 7.7). WRITTEN BY scripts/art/textures.py: change a",
        "# tile there and run `scripts/art/build.py textures`. One row a tile: its name (a BSP",
        "# texture name), the world units one repeat covers, where it comes from (the credit is",
        "# the source's row in assets/content/LICENSES.md), and the SHA-256 of the pixels (RGB,",
        "# row by row) of assets/textures/src/<name>.png, which `gm-tools art check` holds it to.",
        "",
    ]
    for name, span, source, what, sha in rows:
        out += [
            "[[tile]]",
            f'name = "{name}"',
            f"span = {span}",
            f'source = "{SOURCES[source]}"',
            f'from = "{what}"',
            'licence = "CC0-1.0"',
            f'pixels_sha256 = "{sha}"',
            "",
        ]
    out += ["# Names maps used before there were tiles, and the tile each wears."]
    for old, new in ALIASES:
        out += ["[[alias]]", f'name = "{old}"', f'tile = "{new}"', ""]
    return "\n".join(out)


def main():
    global CACHE
    ap = argparse.ArgumentParser()
    ap.add_argument("--cache", default=os.environ.get("GM_ART_CACHE", os.path.expanduser("~/.cache/gamengine/art")))
    ap.add_argument("--out", default=os.path.join(ROOT, "assets", "textures"))
    ap.add_argument("--verify", action="store_true")
    ap.add_argument("--sheet")
    ap.add_argument("names", nargs="*")
    args = ap.parse_args()
    CACHE = args.cache
    src = os.path.join(args.out, "src")
    os.makedirs(src, exist_ok=True)
    assert all(len(t[0]) <= 15 for t in TILES), "a BSP texture name holds 15 characters"
    rows, made, bad = [], [], []
    for name, span, source, what, recipe in TILES:
        path = os.path.join(src, f"{name}.png")
        if args.names and name not in args.names:
            rows.append((name, span, source, what, pixels_sha256(Image.open(path))))
            continue
        im = recipe().convert("RGB")
        assert im.size == (SIDE, SIDE), name
        sha = pixels_sha256(im)
        if args.verify:
            if not os.path.exists(path) or pixels_sha256(Image.open(path)) != sha:
                bad.append(name)
        else:
            im.save(path, optimize=True)
        rows.append((name, span, source, what, sha))
        made.append((name, im))
        print(f"textures: {name} {sha[:12]}")
    text = toml_text(rows)
    toml = os.path.join(args.out, "textures.toml")
    if args.verify:
        if open(toml).read() != text:
            bad.append("textures.toml")
        if bad:
            sys.exit("textures: NOT what the sources make: " + ", ".join(bad))
        print(f"textures: {len(rows)} tiles are what their sources make")
    else:
        open(toml, "w").write(text)
    if args.sheet:
        cols = 8
        sheet = Image.new("RGB", (cols * 260, ((len(made) + cols - 1) // cols) * 280), (20, 20, 24))
        d = ImageDraw.Draw(sheet)
        for i, (name, im) in enumerate(made):
            x, y = (i % cols) * 260, (i // cols) * 280
            sheet.paste(im.resize((256, 256), Image.LANCZOS), (x, y + 20))
            d.text((x + 4, y + 4), name, fill=(255, 255, 0))
        sheet.save(args.sheet, quality=90)


if __name__ == "__main__":
    main()
