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
import math
import os
import sys

from PIL import Image, ImageChops, ImageDraw, ImageEnhance, ImageFilter, ImageOps, ImageStat

SIDE = 512
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))

VILLAGE = "quaternius-medieval-village"
VILLAGE_DIR = "unpacked/Medieval Village MegaKit[Standard]/Textures"
NATURE_DIR = "quaternius-stylized-nature/unpacked/Textures"
PROPS_DIR = "quaternius-fantasy-props/unpacked/Textures"
SOURCES = {
    "village": "Medieval Village MegaKit (Standard), by Quaternius",
    "nature": "Stylized Nature MegaKit (Standard), by Quaternius",
    "props": "Fantasy Props MegaKit (Standard), by Quaternius",
    "ph_dirt": "Dirt Floor, by eye-candy.xyz (Poly Haven)",
    "ph_metal": "Rusty Metal 02, by Rob Tuytel (Poly Haven)",
    "ph_farm_soil": "Farm Soil, by Amal Kumar (Poly Haven)",
    "ph_dirt_path": "Stony Dirt Path, by eye-candy.xyz (Poly Haven)",
    "ph_mud": "Brown Mud, by Rob Tuytel (Poly Haven)",
    "ph_leaves": "Forest Leaves 02, by Rob Tuytel (Poly Haven)",
    "ph_scree": "Rocky Trail, by Amal Kumar (Poly Haven)",
    "ph_pebbles": "River Small Rocks, by Rob Tuytel and Rico Cilliers (Poly Haven)",
    "ph_rock": "Rock Face, by Greg Zaal and Dario Barresi (Poly Haven)",
    "ours": "Drawn by scripts/art/textures.py, by the game's authors",
}

CACHE = ""


def village(name):
    """A base-colour sheet of the village kit, 2048 a side."""
    path = os.path.join(CACHE, VILLAGE, VILLAGE_DIR, f"T_{name}_BaseColor.png")
    return Image.open(path).convert("RGB")


def nature(name, mode="RGB"):
    """A sheet of the stylized nature kit (what its trees and rocks wear)."""
    return Image.open(os.path.join(CACHE, NATURE_DIR, f"{name}.png")).convert(mode)


def props(name):
    """A trim sheet of the fantasy props kit, 2048 a side."""
    return Image.open(os.path.join(CACHE, PROPS_DIR, f"T_{name}_BaseColor.png")).convert("RGB")


def polyhaven(name, file=None):
    """A 1k diffuse photograph of Poly Haven's (most are <name>_diff_1k.jpg; a few say diffuse)."""
    path = os.path.join(CACHE, f"polyhaven-{name.replace('_', '-')}", file or f"{name}_diff_1k.jpg")
    return Image.open(path).convert("RGB")


def fit(im, side=SIDE):
    return im.resize((side, side), Image.LANCZOS)


def fit_wrapped(im, side=SIDE):
    """`fit` of a picture that tiles: its edges resampled from the other side, not clamped."""
    w, h = im.size
    pad_w, pad_h = w // 8, h // 8
    big = wrap3(im).crop((w - pad_w, h - pad_h, 2 * w + pad_w, 2 * h + pad_h))
    pad = side // 8
    return big.resize((side + 2 * pad, side + 2 * pad), Image.LANCZOS).crop((pad, pad, side + pad, side + pad))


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


def earth(photo, mul, bright, keep, sat, contrast=1.0, radius=90, file=None, stones=False):
    """`ground` for another of Poly Haven's photographs, fitted so that it wraps. With
    `stones` it is flattened and painted at the photograph's own 1024 and fitted after,
    so that pebbles keep their shapes (at 512 the paint's median takes them)."""
    if stones:
        im = polyhaven(photo, file)
        painted = paint(flatten(im, radius * im.size[0] // SIDE, keep=keep))
        return grade(fit_wrapped(painted), mul, bright, sat=sat, contrast=contrast)
    flat = flatten(fit_wrapped(polyhaven(photo, file)), radius, keep=keep)
    return grade(paint(flat), mul, bright, sat=sat, contrast=contrast)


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


def blades(base, seed, layers, lean=22, reach=(8, 14), width=(5, 3), place=None):
    """Short blades leaning every way, painted over `base` a layer a tone: `layers` is
    ((tone, count), ...); `place(r)` says where a blade stands (anywhere by default)."""
    r = rng(seed)
    for tone, count in layers:
        layer = Image.new("RGB", (SIDE, SIDE), (0, 0, 0))
        mask = Image.new("L", (SIDE, SIDE), 0)
        inks, marks = ImageDraw.Draw(layer), ImageDraw.Draw(mask)
        for _ in range(count):
            x, y = place(r) if place else (r() * SIDE, r() * SIDE)
            dx, dy = (r() - 0.5) * lean, -(reach[0] + r() * reach[1])
            shade = 0.85 + 0.3 * r()
            ink = tuple(min(255, int(c * shade)) for c in tone)
            # Drawn at its place and one tile over each way, so that it wraps.
            for ox in (-SIDE, 0, SIDE):
                for oy in (-SIDE, 0, SIDE):
                    line = [(x + ox, y + oy), (x + dx + ox, y + dy + oy)]
                    inks.line(line, fill=ink, width=width[0])
                    marks.line(line, fill=255, width=width[1])
        base = Image.composite(layer, base, blur(mask.convert("RGB"), 0.8).convert("L"))
    return base


def grass():
    """Rough grass: short blades leaning every way, painted over dark earth in tufts."""
    base = overlay(Image.new("RGB", (SIDE, SIDE), (74, 80, 44)), speckle(81, cell=64), 0.5)
    return blades(base, 82, (((58, 66, 36), 1500), ((92, 100, 52), 1700), ((120, 124, 66), 700)))


# --- the land (the valley's grounds and its building surfaces) -----------------------------

def stamp(im, mark, x, y, mask=None):
    """Paste `mark` with its middle at (x, y), and again one tile over where it crosses an
    edge, so that the picture still wraps."""
    w, h = mark.size
    for ox in (-SIDE, 0, SIDE):
        for oy in (-SIDE, 0, SIDE):
            at = (int(x - w / 2) + ox, int(y - h / 2) + oy)
            if -w < at[0] < SIDE and -h < at[1] < SIDE:
                im.paste(mark, at, mask if mask is not None else mark)


def knots(r, count, amount):
    """A wobble that comes back to itself across the picture: `count` random knots, joined
    straight, as an offset at every texel along x."""
    k = [(r() - 0.5) * 2 * amount for _ in range(count)]
    step = SIDE / count
    out = []
    for x in range(SIDE):
        i, f = int(x // step), (x % step) / step
        out.append(k[i] * (1 - f) + k[(i + 1) % count] * f)
    return out


def bands(pitch, width, seed, wobble=3.0, soft=2.0, at=0.0):
    """Lines along x every `pitch` texels from `at`, each `width` wide and wobbling a
    little, as a grey mask (255 on the line)."""
    r = rng(seed)
    mask = Image.new("L", (SIDE, SIDE), 0)
    d = ImageDraw.Draw(mask)
    y = at
    while y < SIDE:
        off = knots(r, 8, wobble)
        for oy in (-SIDE, 0, SIDE):
            pts = [(x, y + oy + off[x]) for x in range(0, SIDE, 8)] + [(SIDE, y + oy + off[0])]
            d.line(pts, fill=255, width=width)
        y += pitch
    return blur(mask.convert("RGB"), soft).convert("L")


def flowers(im, seed, kinds):
    """Small flowers dotted over the grass: `kinds` is ((colour, count, size), ...)."""
    r = rng(seed)
    for colour, count, size in kinds:
        for _ in range(count):
            x, y = r() * SIDE, r() * SIDE
            s = size + int(r() * 2)
            mark = Image.new("RGB", (s * 2 + 2, s * 2 + 2), colour)
            m = Image.new("L", mark.size, 0)
            ImageDraw.Draw(m).ellipse([1, 1, 2 * s, 2 * s], fill=255)
            stamp(im, grade(mark, bright=0.9 + 0.2 * r()), x, y, m.filter(ImageFilter.GaussianBlur(0.6)))
    return im


def short_blades(base, seed, layers, lean, reach, width, place=None):
    """As `blades`, for blades a few texels wide: each blade's ink runs a texel and a half
    past both of its ends, so that the softened mask never reaches past the ink (on a blade
    of `blades`' widths that showed as a dark speck at every tip); `place(r)` says where a
    blade stands (anywhere by default)."""
    r = rng(seed)
    for tone, count in layers:
        layer = Image.new("RGB", (SIDE, SIDE), (0, 0, 0))
        mask = Image.new("L", (SIDE, SIDE), 0)
        inks, marks = ImageDraw.Draw(layer), ImageDraw.Draw(mask)
        for _ in range(count):
            x, y = place(r) if place else (r() * SIDE, r() * SIDE)
            dx, dy = (r() - 0.5) * lean, -(reach[0] + r() * reach[1])
            shade = 0.85 + 0.3 * r()
            ink = tuple(min(255, int(c * shade)) for c in tone)
            n = math.hypot(dx, dy)
            ex, ey = 1.5 * dx / n, 1.5 * dy / n
            for ox in (-SIDE, 0, SIDE):
                for oy in (-SIDE, 0, SIDE):
                    inks.line([(x - ex + ox, y - ey + oy), (x + dx + ex + ox, y + dy + ey + oy)],
                              fill=ink, width=width[0])
                    marks.line([(x + ox, y + oy), (x + dx + ox, y + dy + oy)], fill=255, width=width[1])
        base = Image.composite(layer, base, blur(mask.convert("RGB"), 0.8).convert("L"))
    return base


def meadow():
    """Pasture: `grass` in fresher tones over a greener ground, lighter, with clover and
    buttercups here and there. Its blades are short and fine (G10, 2026-12-27): 9 to 24 cm
    long and 3 to 6 cm wide at the meadow's 8 m a repeat, where they were 12 to 34 cm and
    8 cm, which at a body's feet read as a field of yellow matchsticks; the palest tone is
    fewer and less yellow. The whole is graded back to the old tile's mean, which the far
    ground and every tint of the meadow are measured against."""
    base = overlay(Image.new("RGB", (SIDE, SIDE), (98, 118, 60)), speckle(83, cell=64), 0.35)
    out = short_blades(base, 84, (((88, 114, 52), 3000), ((116, 146, 64), 3800), ((144, 162, 80), 1120)),
                       lean=15.4, reach=(5.6, 9.8), width=(5, 2))
    out = flowers(out, 85, (((236, 232, 214), 60, 1), ((232, 200, 52), 40, 1)))
    mean = ImageStat.Stat(out).mean
    return grade(out, mul=tuple(w / m for w, m in zip((103.6, 125.6, 59.0), mean)))


def field_soil():
    """Ploughed ground: Poly Haven's farm soil, painted, with a furrow every 32 texels along
    x (half a metre at 256 units a repeat): a dark trough, a lit crest."""
    soil = earth("farm_soil", (1.0, 0.92, 0.82), 1.3, 0.15, 0.8, 0.9)
    trough = bands(32, 9, 91, soft=3.5)
    crest = bands(32, 7, 91, soft=3.0, at=16)
    out = Image.composite(grade(soil, bright=0.68), soil, trough)
    return Image.composite(grade(out, bright=1.14, sat=0.9), out, crest.point(lambda v: v * 3 // 4))


def field_crop():
    """A growing strip: `field_soil` under a row of short green-gold strokes every 64
    texels (a metre), on every other crest."""
    soil = field_soil()

    def row(r):
        return r() * SIDE, 16 + 64 * int(r() * 8) + (r() + r() + r() - 1.5) * 13

    return blades(soil, 95, (((92, 110, 42), 3000), ((134, 144, 56), 3000), ((178, 170, 84), 1100)),
                  lean=16, reach=(7, 11), place=row)


def smooth(im, size):
    """A harder paint: the grit gone and the shapes kept (a median of `size`)."""
    return wrapped(im, lambda c: c.filter(ImageFilter.MedianFilter(size)), pad=size * 2)


def earth_road():
    """A cart road, laid along the road: Poly Haven's stony dirt path, painted pale, two worn
    ruts along x a quarter and three quarters across (a cart's wheels are 2 m apart and the
    tile is 4 m), packed smooth and darker, and a grassy crown between them."""
    road = earth("stony_dirt_path", (1.06, 1.0, 0.88), 3.2, 0.1, 0.5, 0.7, stones=True)
    packed = grade(smooth(road, 7), (0.98, 0.96, 0.92), 0.9)
    track = grade(smooth(road, 9), (0.97, 0.94, 0.9), 0.84)
    lips = grade(road, bright=1.06)
    out = road
    for y in (128, 384):
        out = Image.composite(lips, out, bands(SIDE, 64, 101 + y, wobble=4.0, soft=6.0, at=y))
        out = Image.composite(packed, out, bands(SIDE, 46, 101 + y, wobble=4.0, soft=4.0, at=y))
        out = Image.composite(track, out, bands(SIDE, 16, 101 + y, wobble=4.0, soft=4.0, at=y))

    def crown(r):
        return r() * SIDE, 256 + (r() + r() + r() - 1.5) * 50

    out = blades(out, 103, (((96, 110, 54), 650), ((124, 136, 66), 650), ((150, 156, 82), 200)),
                 lean=14, reach=(5, 8), place=crown)

    def verge(r):
        return r() * SIDE, (r() + r() - 1.0) * 26

    return blades(out, 104, (((100, 112, 56), 110), ((128, 136, 68), 90)), lean=14, reach=(4, 7), place=verge)


def mud():
    """Farmyard mud: Poly Haven's brown mud, painted, darker and fuller than `dirt`, with
    wetter patches."""
    wet = blur(speckle(111, cell=32).point(lambda v: 255 if v > 150 else 0).convert("RGB"), 6).convert("L")
    base = earth("brown_mud", (1.0, 0.84, 0.66), 0.84, 0.3, 1.15, 0.95)
    return Image.composite(grade(blur(base, 1.5), (0.95, 0.95, 1.0), 0.8, sat=1.1), base, wet)


def forest_floor():
    """The floor of a wood: Poly Haven's leaf litter and twigs, painted, flattened until it
    is a ground and not a pattern, dulled toward the wood's olive."""
    return earth("forest_leaves_02", (0.80, 0.90, 0.78), 0.86, 0.04, 0.72, 0.9, radius=60,
                 file="forest_leaves_02_diffuse_1k.jpg")


def rock():
    """Crags and quarry faces: Poly Haven's rock face, painted with its cracks kept,
    flattened hard (its dark marks laid a lattice over a crag of 4 by 4 repeats), a cool
    grey. The nature kit's rock sheet is an atlas of facets that does not tile: rejected."""
    return earth("rock_face", (0.92, 0.97, 1.06), 1.85, 0.04, 0.15, 0.85, radius=14, stones=True)


def scree():
    """Loose stone under crags and on spoil: Poly Haven's rocky trail, painted with its
    stones kept, greyed toward `rock`."""
    return earth("rocky_trail", (0.97, 0.97, 1.0), 1.14, 0.1, 0.35, 1.05, stones=True)


def gravel():
    """Fords and stream beds: Poly Haven's river stones, painted with their shapes kept,
    browner and finer than `scree`."""
    return earth("river_small_rocks", (1.02, 0.98, 0.92), 1.12, 0.1, 0.6, 1.1, stones=True)


def stone_rough():
    """Dry-stone and rubble walls: the dungeon's rough courses, in a warm grey for the open."""
    return grade(rock_rows(), (1.0, 0.99, 0.96), 0.98, sat=0.5)


def thatch():
    """Thatch: the fantasy props kit's straw strip stood on end as the ground of each
    course, fine straws drawn over it in its own tones, a shadow under each course and the
    butts of the course above it pale."""
    # The strip is 2048 by 100 with its straw along x (and its twine binding at 1100 to 1300,
    # left out): on end and a quarter the size it is a column 25 wide with the straw
    # upright; columns from random heights side by side make a field of straw.
    sheet = props("Trim_Props")
    strip = Image.new("RGB", (1500, 100))
    strip.paste(sheet.crop((350, 8, 1100, 108)), (0, 0))
    strip.paste(sheet.crop((1300, 8, 2048, 108)), (750, 0))
    column = strip.transpose(Image.ROTATE_90).resize((25, 375), Image.LANCZOS)
    r = rng(121)
    field = Image.new("RGB", (SIDE + 25, SIDE))
    for k in range(SIDE // 25 + 1):
        piece = ImageChops.offset(column, 0, int(r() * 375))
        for y in range(0, SIDE, 375):
            field.paste(piece, (k * 25, y))
    field = grade(blur(field.crop((0, 0, SIDE, SIDE)), 2.5), (0.94, 0.86, 0.70), 0.86, sat=0.85)
    # Straws: thin strokes nearly upright, dark, mid and pale, each course's own.
    course = SIDE // 8
    strands = Image.new("RGB", (SIDE, SIDE))
    for k in range(8):
        piece = ImageChops.offset(field, int(r() * SIDE), int(r() * SIDE)).crop((0, 0, SIDE, course))
        strands.paste(grade(piece, bright=0.9 + 0.14 * r()), (0, k * course))
    ink = ImageDraw.Draw(strands)
    for tone, count in (((96, 74, 38), 2000), ((150, 122, 66), 3000), ((196, 168, 104), 1200)):
        for _ in range(count):
            x, y = r() * SIDE, r() * SIDE
            dx, dy = (r() - 0.5) * 6, 24 + r() * 30
            shade = 0.85 + 0.3 * r()
            c = tuple(min(255, int(v * shade)) for v in tone)
            for ox in (-SIDE, 0, SIDE):
                for oy in (-SIDE, 0, SIDE):
                    ink.line([(x + ox, y + oy), (x + dx + ox, y + dy + oy)], fill=c, width=1 + int(r() * 1.6))
    out = blur(strands, 0.6)
    butts = bands(course, 10, 122, wobble=4.0, soft=3.0, at=course - 7)
    shadow = bands(course, 12, 122, wobble=4.0, soft=5.0, at=6)
    out = Image.composite(grade(out, bright=1.12), out, butts.point(lambda v: v * 2 // 3))
    return Image.composite(grade(out, bright=0.5), out, shadow)


def bark():
    """Logs, a palisade: the nature kit's tree bark, a notch duller and browner, so that a
    log and a tree agree."""
    return grade(fit(nature("Bark_NormalTree")), (0.92, 0.96, 1.0), 0.86, sat=0.72)


def leaves():
    """Opaque foliage (a hedge, a far crown): the nature kit's leaf cluster stamped at random
    turns and sizes over a dark green ground until no gap shows, the deeper the darker,
    in the greens of a summer crown."""
    card = nature("Leaves_NormalTree_C", "RGBA")
    green = ImageOps.colorize(ImageOps.grayscale(card), (12, 24, 10), (132, 162, 80), (58, 88, 38),
                              blackpoint=40, whitepoint=170, midpoint=100)
    card = Image.merge("RGBA", (*green.split(), card.getchannel("A")))
    out = Image.new("RGB", (SIDE, SIDE), (18, 30, 14))
    r = rng(131)
    count = 460
    for i in range(count):
        size = int(70 + r() * 50)
        mark = card.resize((size, size), Image.LANCZOS).rotate(r() * 360, Image.BICUBIC)
        rgb = grade(mark.convert("RGB"), bright=0.5 + 0.6 * i / count + 0.1 * r())
        stamp(out, rgb, r() * SIDE, r() * SIDE, mark.getchannel("A"))
    # The stamps' order leaves darker streaks that repeat across a big face: flattened out.
    return flatten(out, 24, keep=0.2)


def snow():
    """Snow lying on a mountain: a cool white ground in soft drifts at three sizes, each
    drift's hollow shaded blue-grey on the side away from the light and its crest lit, a
    fine grain; its lowest frequencies partly taken out, so that a slope of it is one field."""
    out = Image.new("RGB", (SIDE, SIDE), (232, 237, 244))
    for seed, cell, depth, off in ((141, 128, 1.0, 14), (142, 64, 0.8, 8), (143, 32, 0.5, 4)):
        drift = speckle(seed, cell=cell).point(lambda v: max(0, min(255, (v - 120) * 6)))
        drift = blur(drift.convert("RGB"), cell / 12).convert("L")
        moved = ImageChops.offset(drift, off, off)
        hollow = ImageChops.subtract(moved, drift).point(lambda v, d=depth: min(255, int(v * 2.0 * d)))
        crest = ImageChops.subtract(drift, moved).point(lambda v, d=depth: min(255, int(v * 1.5 * d)))
        out = Image.composite(grade(out, (0.84, 0.89, 0.97)), out, blur(hollow.convert("RGB"), 1.5).convert("L"))
        out = Image.composite(grade(out, bright=1.05), out, blur(crest.convert("RGB"), 1.5).convert("L"))
    out = overlay(out, speckle(144, cell=4), 0.06)
    return flatten(out, 160, keep=0.6)


def water():
    """A stream's surface, opaque: teal water with darker drifts, soft ripples drawn along x
    (the flow) in a dark and a light tone, a few pale glints on their crests."""
    base = Image.new("RGB", (SIDE, SIDE), (66, 104, 116))
    deep = Image.new("RGB", (SIDE, SIDE), (50, 84, 100))
    out = Image.composite(deep, base, blur(speckle(151, cell=128).convert("RGB"), 16).convert("L"))
    for seed, tone, amount in ((152, (40, 68, 82), 0.6), (153, (104, 142, 150), 0.5)):
        lines = bands(24, 4, seed, wobble=7.0, soft=3.0, at=seed % 11)
        out = Image.composite(Image.new("RGB", (SIDE, SIDE), tone), out, lines.point(lambda v, a=amount: int(v * a)))
    r = rng(154)
    ink = ImageDraw.Draw(out)
    for _ in range(64):
        x, y = r() * SIDE, r() * SIDE
        dx, dy = 20 + r() * 40, (r() - 0.5) * 3
        for ox in (-SIDE, 0, SIDE):
            for oy in (-SIDE, 0, SIDE):
                ink.line([(x + ox, y + oy), (x + dx + ox, y + dy + oy)], fill=(140, 170, 172), width=2)
    return flatten(blur(out, 1.4), 64, keep=0.4)


# --- the country (the six outer zones' grounds, LOOK.md 15.6) -------------------------------

def inside(mask, r, tries=12):
    """A place where `mask` is set, found by trying (the last try if none is)."""
    px = mask.load()
    for _ in range(tries):
        x, y = r() * SIDE, r() * SIDE
        if px[int(x) % SIDE, int(y) % SIDE] > 127:
            return x, y
    return x, y


def meander(seed, at, amp, width, soft=1.2):
    """A creek across the picture along x from `at`: a smooth wander of about `amp` texels
    (four sines that come back to themselves across the tile), `width` wide, as a grey mask."""
    r = rng(seed)
    waves = [(k, r() * 2 * math.pi, amp / (k * 0.9)) for k in (1, 2, 3, 5)]
    mask = Image.new("L", (SIDE, SIDE), 0)
    d = ImageDraw.Draw(mask)
    pts = [(x, at + sum(a * math.sin(2 * math.pi * k * x / SIDE + p) for k, p, a in waves)) for x in range(0, SIDE + 4, 4)]
    for oy in (-SIDE, 0, SIDE):
        d.line([(x, y + oy) for x, y in pts], fill=255, width=width)
    return blur(mask.convert("RGB"), soft).convert("L")


def turf():
    """Downland turf: grass grazed short, pale and grey-green, close set and low in contrast
    (blades 4 to 10 texels, 5 to 12 cm at 6 m a repeat), lighter and darker in soft drifts
    of 128 texels, with thyme, bird's-foot and eyebright dotted small and the chalk showing
    through in a few pale specks."""
    base = overlay(Image.new("RGB", (SIDE, SIDE), (140, 152, 100)), speckle(171, cell=128), 0.3)
    out = short_blades(base, 172, (((124, 138, 88), 3600), ((150, 162, 106), 4200), ((174, 182, 128), 1400)),
                       lean=12, reach=(4, 6), width=(4, 2))
    out = flowers(out, 173, (((228, 226, 214), 70, 1), ((176, 138, 186), 60, 1), ((224, 200, 84), 40, 1),
                             ((238, 238, 232), 50, 1)))
    return flatten(out, 96, keep=0.6)


def worn_turf():
    """Ground a camp has trampled: dull olive turf grazed short (blades 3 to 9 texels) in
    patches over bare brown earth that shows between them, about two fifths of the ground in
    patches of 40 texels, the earth mottled and dotted with grit; no flowers."""
    base = overlay(Image.new("RGB", (SIDE, SIDE), (118, 98, 72)), speckle(181, cell=32), 0.45)
    base = flowers(base, 182, (((92, 80, 64), 160, 1), ((150, 136, 112), 120, 1)))
    grass = blur(speckle(183, cell=40).point(lambda v: 255 if v > 116 else 0).convert("RGB"), 4).convert("L")
    out = short_blades(base, 184, (((98, 104, 64), 4200), ((122, 124, 78), 4600), ((144, 142, 94), 1300)),
                       lean=12, reach=(3, 6), width=(4, 2), place=lambda r: inside(grass, r))
    return flatten(out, 96, keep=0.6)


def heather():
    """Heather moor: low bushes of fine foliage, olive to rust, close set over dark peat that
    shows between them, purple bloom in drifts over half of them."""
    base = overlay(Image.new("RGB", (SIDE, SIDE), (74, 58, 52)), speckle(161, cell=16), 0.4)
    bush = speckle(162, cell=12).point(lambda v: 255 if v > 70 else 0)
    bush = blur(bush.convert("RGB"), 2).convert("L")
    bloom = blur(speckle(163, cell=128).point(lambda v: 255 if v > 100 else 0).convert("RGB"), 14).convert("L")
    out = blades(base, 164, (((90, 74, 56), 5200), ((124, 106, 76), 5600), ((154, 136, 96), 3600), ((132, 134, 98), 1400)),
                 lean=10, reach=(2, 4), width=(4, 2), place=lambda r: inside(bush, r))
    tips = blades(out, 165, (((142, 96, 134), 5200), ((174, 122, 164), 3800), ((204, 154, 190), 1400)),
                  lean=8, reach=(1, 3), width=(3, 2), place=lambda r: inside(bush, r))
    out = Image.composite(tips, out, bloom.point(lambda v: v * 4 // 5))
    return flatten(out, 96, keep=0.5)


def marsh():
    """Salt marsh: low grey-green mats (silver purslane, olive cord grass) over Poly Haven's
    brown mud made grey, two thin winding creeks with dark banks and a sheen of water, a few
    pans of standing water, sea lavender here and there."""
    mud = grade(earth("brown_mud", (0.86, 0.92, 0.98), 1.2, 0.2, 0.25, 0.8), sat=0.5)
    mats = speckle(171, cell=40).point(lambda v: 255 if v > 80 else 0)
    creeks = ImageChops.lighter(meander(172, 120, 34, 4), meander(173, 330, 46, 3))
    mats = ImageChops.subtract(mats, creeks.point(lambda v: 255 if v > 20 else 0).filter(ImageFilter.MaxFilter(9)))
    mats = blur(mats.convert("RGB"), 1.5).convert("L")
    out = blades(mud, 175, (((92, 108, 82), 4200), ((122, 138, 106), 5200), ((154, 166, 136), 2600), ((136, 134, 86), 1200)),
                 lean=12, reach=(3, 5), width=(4, 2), place=lambda r: inside(mats, r, 16))
    banks = blur(creeks.filter(ImageFilter.MaxFilter(5)).convert("RGB"), 1.5).convert("L")
    out = Image.composite(grade(mud, (0.9, 0.93, 0.96), 0.85), out, banks.point(lambda v: v * 3 // 4))
    pans = speckle(176, cell=64).point(lambda v: 255 if v > 212 else 0)
    water = blur(ImageChops.lighter(pans, creeks.filter(ImageFilter.MinFilter(3))).convert("RGB"), 1.0).convert("L")
    sheen = overlay(Image.new("RGB", (SIDE, SIDE), (118, 130, 136)), speckle(177, cell=32), 0.25)
    out = Image.composite(sheen, out, water.point(lambda v: v * 3 // 5))
    out = flowers(out, 178, (((150, 120, 168), 90, 1),))
    return flatten(out, 96, keep=0.5)


def reeds():
    """A reed bed: dense tall stems bowed up the picture by one wind, straw and green in
    drifts of 128 texels, feathery brown heads among them, dark water and mud deep in it."""
    base = overlay(Image.new("RGB", (SIDE, SIDE), (52, 56, 38)), speckle(181, cell=32), 0.4)
    green = blur(speckle(184, cell=128).convert("RGB"), 12).convert("L")
    gold = blades(base, 182, (((92, 88, 50), 5000), ((150, 140, 84), 5200), ((188, 176, 112), 3200), ((214, 200, 140), 900)),
                  lean=26, reach=(14, 22), width=(3, 2))
    grn = blades(base, 182, (((70, 84, 44), 5000), ((112, 128, 66), 5200), ((150, 160, 92), 3200), ((176, 184, 120), 900)),
                 lean=26, reach=(14, 22), width=(3, 2))
    out = Image.composite(grn, gold, green)
    out = flowers(out, 183, (((116, 86, 60), 420, 2), ((146, 110, 76), 220, 2)))
    return flatten(out, 96, keep=0.5)


def chalk():
    """A chalk cliff's face: Poly Haven's rock face, painted, its cracks kept, made a soft
    cream white; bedding laid level on the face (along x) every 40 to 90 texels, a line of
    small grey flints along every other bed, grey-green stains run down."""
    rock = earth("rock_face", (1.0, 1.0, 1.0), 1.85, 0.04, 0.15, 0.85, radius=14, stones=True)
    lo = ImageOps.grayscale(rock).point(lambda v: int(170 + (v - 128) * 0.75))
    out = ImageOps.colorize(lo, (128, 126, 118), (244, 242, 232), (210, 206, 194), blackpoint=70, whitepoint=250, midpoint=170)
    r = rng(191)
    beds, y = [], 10.0
    while y < SIDE - 30:
        beds.append(y)
        y += 40 + r() * 50
    flint = Image.new("L", (SIDE, SIDE), 0)
    d = ImageDraw.Draw(flint)
    for i, y0 in enumerate(beds):
        line = bands(SIDE, 2, 193 + i, wobble=4.0, soft=1.5, at=y0)
        out = Image.composite(grade(out, bright=0.84), out, line.point(lambda v: v * 2 // 5))
        if i % 2:
            continue
        off = knots(r, 8, 4.0)
        x = r() * 20
        while x < SIDE:
            w, h = 3 + r() * 6, 2 + r() * 3
            yy = y0 + 8 + off[int(x) % SIDE] + (r() - 0.5) * 5
            for ox in (-SIDE, 0, SIDE):
                d.ellipse([x + ox - w / 2, yy - h / 2, x + ox + w / 2, yy + h / 2], fill=200)
            x += w + 6 + r() * 34
    flint = blur(flint.convert("RGB"), 1.0).convert("L")
    out = Image.composite(Image.new("RGB", (SIDE, SIDE), (92, 94, 98)), out, flint)
    stain = Image.new("L", (SIDE, SIDE), 0)
    d = ImageDraw.Draw(stain)
    for _ in range(22):
        x, y, ln = r() * SIDE, r() * SIDE, 40 + r() * 160
        for ox in (-SIDE, 0, SIDE):
            for oy in (-SIDE, 0, SIDE):
                d.line([(x + ox, y + oy), (x + ox + (r() - 0.5) * 6, y + oy + ln)], fill=120, width=int(3 + r() * 6))
    stain = blur(stain.convert("RGB"), 6).convert("L")
    out = Image.composite(grade(out, (0.86, 0.9, 0.86), 0.9), out, stain)
    return flatten(out, 120, keep=0.6)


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
    ("meadow", 256, "ours", "drawn by the script", meadow),
    ("field_soil", 256, "ph_farm_soil", "farm_soil, painted, furrows drawn", field_soil),
    ("field_crop", 256, "ph_farm_soil", "farm_soil, painted, furrows and rows of a crop drawn", field_crop),
    ("earth_road", 128, "ph_dirt_path", "stony_dirt_path, painted, two ruts and a grassy crown drawn", earth_road),
    ("mud", 256, "ph_mud", "brown_mud, painted, dark", mud),
    ("forest_floor", 256, "ph_leaves", "forest_leaves_02, painted, flattened", forest_floor),
    ("rock", 256, "ph_rock", "rock_face, painted, flattened, grey", rock),
    ("scree", 256, "ph_scree", "rocky_trail, painted, greyed", scree),
    ("gravel", 192, "ph_pebbles", "river_small_rocks, painted", gravel),
    ("stone_rough", 192, "village", "T_RockTrim, the rock courses, warm", stone_rough),
    ("thatch", 192, "props", "T_Trim_Props, the straw strip, in courses, straws drawn", thatch),
    ("bark", 128, "nature", "Bark_NormalTree, a notch duller", bark),
    ("leaves", 256, "nature", "Leaves_NormalTree_C, clusters packed opaque", leaves),
    ("snow", 256, "ours", "drawn by the script", snow),
    ("water", 128, "ours", "drawn by the script", water),
    ("heather", 256, "ours", "drawn by the script", heather),
    ("marsh", 256, "ph_mud", "brown_mud, painted, greyed, mats, creeks and pans drawn", marsh),
    ("reeds", 256, "ours", "drawn by the script", reeds),
    ("chalk", 256, "ph_rock", "rock_face, painted, made cream white, beds and flints drawn", chalk),
    ("turf", 192, "ours", "drawn by the script", turf),
    ("worn_turf", 192, "ours", "drawn by the script", worn_turf),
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
