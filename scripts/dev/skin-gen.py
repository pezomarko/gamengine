#!/usr/bin/env python3
"""The skin (LOOK.md 2), drawn by script from the palette: wood holds your things, paper is
the game speaking. Writes `skin.toml` (the six faces and every piece) and the pieces' PNGs
into `assets/content/ui/`, and removes the PNGs there that it did not write.

Everything is flat and counted in dots, as the mockups are (a dot is two pixels at 1080p):
lines one dot wide, no curve, no gradient. So a piece of straight lines is ONE file, at one
texel a dot, and the content tool enlarges it for the denser atlases without a loss; only
a piece with a slope or a curve (the marks, the padlock, the coins, the rings, the cursors,
the silhouettes) is drawn again for each density (`name@2x.png` ...), finer, not enlarged.

A nine-slice's middle is stretched by the client, so nothing in a middle varies along the
way it is stretched.

It also draws the glyphs of kinds (`../icons/kind_<kind>.png`, 32 dots: what a cell shows of
an ability or a thing that has no picture of its own, LOOK.md 2.5) and writes the palette as
the client's constants (`crates/gm-client/src/ui/theme/palette.rs`:
linear light, as the HUD's shader counts), which a test of the client holds to the table.

    scripts/dev/skin-gen.py [assets/content/ui] [crates/gm-client/src/ui/theme/palette.rs]

Needs Pillow. The same sources give the same bytes.
"""
import math
import os
import re
import sys
import tomllib

from PIL import Image, ImageDraw

OUT = sys.argv[1] if len(sys.argv) > 1 else "assets/content/ui"
RUST = sys.argv[2] if len(sys.argv) > 2 else "crates/gm-client/src/ui/theme/palette.rs"
DENSITIES = (1, 2, 3, 4)
# A piece with slopes is drawn this many times larger and averaged down.
SS = 8

with open(os.path.join(OUT, "palette.toml"), "rb") as f:
    PALETTE = tomllib.load(f)


def colour(name):
    """A palette colour as RGBA."""
    h = PALETTE[name].lstrip("#")
    if len(h) == 6:
        h += "ff"
    return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4, 6))


C = {name: colour(name) for name in PALETTE}
CLEAR = (0, 0, 0, 0)
WHITE = (255, 255, 255, 255)

# The faces (LOOK.md 2.3): sizes in dots from the top of the ascenders to the bottom of the
# descenders, as ab_glyph counts (Fira Sans: 1.2 em, so 13.2 is an em of 11 dots, 22 px at
# 1080p). What characters each carries is the tool's table (gm-tools `FACES`).
FONTS = [
    ("small", "fira_sans_medium.ttf", 10.8),
    ("text", "fira_sans_medium.ttf", 13.2),
    ("head", "fira_sans_medium.ttf", 16.8),
    ("big", "fira_sans_medium.ttf", 24),
    ("title", "gm_title.ttf", 20),
    ("display", "gm_title.ttf", 34),
]


# ---------------------------------------------------------------- straight pieces
def box(w, h, rings, fill):
    """`w × h` dots: one-dot rings from the outside in, then the fill."""
    img = Image.new("RGBA", (w, h), fill)
    d = ImageDraw.Draw(img)
    for i, c in enumerate(rings):
        if c is not None:
            d.rectangle([i, i, w - 1 - i, h - 1 - i], outline=c)
    return img


def rows(img, y0, y1, c, inside):
    """Rows `y0..y1` in a colour, `inside` dots in from the sides."""
    ImageDraw.Draw(img).rectangle([inside, y0, img.width - 1 - inside, y1 - 1], fill=c)
    return img


def cols(img, x0, x1, c):
    ImageDraw.Draw(img).rectangle([x0, 0, x1 - 1, img.height - 1], fill=c)
    return img


def window():
    # A dark line, a bronze line, a dark bronze line, and the lit upper edge of the wood.
    img = box(16, 16, [C["oak_deep"], C["bronze"], C["bronze_lo"]], C["oak"])
    return rows(img, 3, 4, C["oak_rise"], 3)


def button(fill, line, top=None):
    img = box(12, 12, [C["oak_deep"], line], fill)
    return rows(img, 2, 3, top, 2) if top else img


def button_lead(fill, line=None, foot=None, lip=None):
    img = box(12, 12, [C["bronze_lo"], line or C["bronze_hi"]], fill)
    if foot:
        rows(img, 8, 10, foot, 2)
    if lip:
        rows(img, 2, 4, lip, 2)
    return img


def keycap(fill, line, foot):
    img = box(10, 10, [line], fill)
    return rows(img, 7, 9, foot, 1)


def tab(fill, line):
    img = Image.new("RGBA", (8, 8), fill)
    d = ImageDraw.Draw(img)
    d.line([(0, 0), (7, 0)], fill=line)
    d.line([(0, 0), (0, 7)], fill=line)
    d.line([(7, 0), (7, 7)], fill=line)
    return img


def check(fill, line, mark=None, k=1):
    """A box to tick, 14 dots: with its tick when `mark`."""
    if mark is None:
        return box(14, 14, [line], fill)
    base = box(14, 14, [line], fill).resize((14 * k, 14 * k), Image.NEAREST)
    tick = glyph(GLYPHS["check"], 14, k, mark, pad=2.0)
    base.alpha_composite(tick)
    return base


# ---------------------------------------------------------------- pieces with slopes
def canvas(w, h, k):
    return Image.new("RGBA", (w * k * SS, h * k * SS), CLEAR)


def down(img, k):
    return img.resize((img.width // SS, img.height // SS), Image.BOX)


TOKEN = re.compile(r"[MmLlHhVvCcAaZz]|-?\d*\.?\d+(?:e-?\d+)?")


def arc(p0, rx, ry, big, sweep, p1, steps=24):
    """An SVG arc from `p0` to `p1` as points (the endpoint form made a centre form)."""
    (x0, y0), (x1, y1) = p0, p1
    dx, dy = (x0 - x1) / 2, (y0 - y1) / 2
    lam = dx * dx / (rx * rx) + dy * dy / (ry * ry)
    if lam > 1:
        rx, ry = rx * math.sqrt(lam), ry * math.sqrt(lam)
    num = max(0.0, rx * rx * ry * ry - rx * rx * dy * dy - ry * ry * dx * dx)
    den = rx * rx * dy * dy + ry * ry * dx * dx
    co = (math.sqrt(num / den) if den else 0.0) * (1 if big != sweep else -1)
    cx, cy = co * rx * dy / ry + (x0 + x1) / 2, -co * ry * dx / rx + (y0 + y1) / 2
    a0 = math.atan2((y0 - cy) / ry, (x0 - cx) / rx)
    a1 = math.atan2((y1 - cy) / ry, (x1 - cx) / rx)
    da = a1 - a0
    if sweep and da < 0:
        da += 2 * math.pi
    if not sweep and da > 0:
        da -= 2 * math.pi
    return [(cx + rx * math.cos(a0 + da * i / steps), cy + ry * math.sin(a0 + da * i / steps)) for i in range(1, steps + 1)]


def path(d):
    """The subpaths of an SVG path (M L H V C A Z, either case) as lists of points."""
    t = TOKEN.findall(d)
    out, cur, pen, start, i, cmd = [], [], (0.0, 0.0), (0.0, 0.0), 0, None

    def num():
        nonlocal i
        i += 1
        return float(t[i - 1])

    while i < len(t):
        if t[i].isalpha():
            cmd = t[i]
            i += 1
        rel = cmd.islower()
        ox, oy = pen if rel else (0.0, 0.0)
        c = cmd.upper()
        if c == "Z":
            cur.append(start)
            pen = start
            continue
        if c == "M":
            if cur:
                out.append(cur)
            pen = start = (ox + num(), oy + num())
            cur = [pen]
            cmd = "l" if rel else "L"
        elif c == "L":
            pen = (ox + num(), oy + num())
            cur.append(pen)
        elif c == "H":
            pen = (ox + num(), pen[1])
            cur.append(pen)
        elif c == "V":
            pen = (pen[0], oy + num())
            cur.append(pen)
        elif c == "C":
            p = [pen] + [(ox + num(), oy + num()) for _ in range(3)]
            for s in range(1, 17):
                u = s / 16
                cur.append(tuple(
                    (1 - u) ** 3 * p[0][a] + 3 * (1 - u) ** 2 * u * p[1][a] + 3 * (1 - u) * u * u * p[2][a] + u ** 3 * p[3][a]
                    for a in (0, 1)))
            pen = p[3]
        elif c == "A":
            rx, ry, _, big, sweep = num(), num(), num(), num(), num()
            end = (ox + num(), oy + num())
            cur.extend(arc(pen, rx, ry, bool(big), bool(sweep), end))
            pen = end
    if cur:
        out.append(cur)
    return out


def glyph(shapes, side, k, c, pad=0.0, into=None, at=(0.0, 0.0)):
    """Shapes of a 24-unit square drawn into `side` dots less `pad` a side: `("fill", d)`
    a filled path, `("stroke", d, width)` a line with round ends, `("ring", cx, cy, r,
    width)` a circle's line."""
    img = into or canvas(side, side, k)
    d = ImageDraw.Draw(img)
    u = (side - 2 * pad) * k * SS / 24.0
    o = ((pad + at[0]) * k * SS, (pad + at[1]) * k * SS)

    def pt(p):
        return (o[0] + p[0] * u, o[1] + p[1] * u)

    for shape in shapes:
        if shape[0] == "fill":
            for sub in path(shape[1]):
                d.polygon([pt(p) for p in sub], fill=c)
        elif shape[0] == "stroke":
            w = shape[2] * u
            for sub in path(shape[1]):
                pts = [pt(p) for p in sub]
                d.line(pts, fill=c, width=max(1, round(w)), joint="curve")
                for x, y in (pts[0], pts[-1]):
                    d.ellipse([x - w / 2, y - w / 2, x + w / 2, y + w / 2], fill=c)
        elif shape[0] == "ring":
            _, cx, cy, r, w = shape
            x, y = pt((cx, cy))
            d.ellipse([x - r * u, y - r * u, x + r * u, y + r * u], outline=c, width=max(1, round(w * u)))
    return img if into else down(img, k)


# The marks of the mockups (`campaign/specs/ui-mockups/build.py`), as they are there.
GLYPHS = {
    "check": [("stroke", "M4 12.5l5 5L20 6.5", 3.2)],
    "x": [("stroke", "M5 5l14 14M19 5L5 19", 3.0)],
    "chev": [("stroke", "M8 4l8 8-8 8", 3.2)],
    "pin": [("fill", "M12 1.5l7.5 10.5L12 22.5 4.5 12z")],
    "lock": [("fill", "M5 11h14v10H5z"), ("stroke", "M8.5 11V8a3.5 3.5 0 0 1 7 0v3", 2.4)],
    "star": [("fill", "M12 1.5l3.1 6.6 7.2.9-5.3 5 1.4 7.2-6.4-3.6-6.4 3.6 1.4-7.2-5.3-5 7.2-.9z")],
    "weapon": [("fill", "M20 2l2 0 0 2L10 16l-2-2z"), ("fill", "M5 12l7 7-1.6 1.6-7-7z"), ("fill", "M2.5 19.5l2 2 3-3-2-2z")],
    "off": [("fill", "M12 2l8 3v6c0 5-3.4 9-8 11-4.6-2-8-6-8-11V5z")],
    "armour": [("fill", "M6.5 3.5l3.5 2h4l3.5-2 3 5.5-3.5 1.5V21h-10V10.5L3.5 9z")],
    "head": [("fill", "M4.5 14a7.5 7.5 0 0 1 15 0v6h-5v-6h-1.5v6H4.5z")],
    "legs": [("fill", "M7 2.5h10l1.5 19h-5.5L12 11l-1 10.5H5.5z")],
    "accessory": [("ring", 12, 14, 6, 2.6), ("fill", "M12 2l3 3-3 3-3-3z")],
}


# What a cell shows of a thing without a picture (gm-tools `KINDS`): a bone mark on nothing,
# the cell's own ground under it. The mockups' placeholder glyphs.
KINDS = {
    "attack": GLYPHS["weapon"],
    "second": [("stroke", "M3 17a10 10 0 0 1 18 0", 3.0), ("stroke", "M6 20a7 7 0 0 1 12 0", 2.0), ("stroke", "M12 3v6", 2.4)],
    "guard": GLYPHS["off"],
    "skill": [("fill", "M6 8.5h12a2 2 0 0 1 2 2V16a5 5 0 0 1-5 5H9.5A3.5 3.5 0 0 1 6 17.5z"), ("fill", "M7 4h3v4H7zM11 3h3v5h-3zM15 4h3v4h-3z")],
    "spell": [("fill", "M12 1.5c1 4.5 6.5 6.5 6.5 12.5a6.5 6.5 0 0 1-13 0c0-3 1.4-4.6 3-6.2 0 2 .8 3.2 2 3.2 0-3.2-1-5.5 1.5-9.5z")],
    "signature": GLYPHS["star"],
    "item": [("fill", "M9.5 2h5v2h-1v4l4.6 8a4 4 0 0 1-3.5 6H9.4a4 4 0 0 1-3.5-6l4.6-8V4h-1z")],
}


def mark(name, side, c, pad=0.0):
    return lambda k: glyph(GLYPHS[name], side, k, c, pad)


def turned(draw, quarter_turns):
    return lambda k: draw(k).rotate(-90 * quarter_turns, expand=True)


def disc(k, side, rim, face, shapes=None, ink=None, pad=2.5):
    """A round badge: a rim, a face, and a mark on it."""
    img = canvas(side, side, k)
    d = ImageDraw.Draw(img)
    u = k * SS
    d.ellipse([0, 0, side * u - 1, side * u - 1], fill=rim)
    d.ellipse([0.9 * u, 0.9 * u, (side - 0.9) * u - 1, (side - 0.9) * u - 1], fill=face)
    if shapes:
        glyph(shapes, side, k, ink, pad, into=img)
    return down(img, k)


def coin(k, face, rim):
    img = canvas(12, 12, k)
    d = ImageDraw.Draw(img)
    u = k * SS
    for inset, c in ((0, rim), (1, face), (2.8, rim), (3.6, face)):
        d.ellipse([inset * u, inset * u, (12 - inset) * u - 1, (12 - inset) * u - 1], fill=c)
    return down(img, k)


def waypoint(k):
    """A gold lozenge, an ink line round it and a gold one round that: seen over any wall."""
    img = canvas(22, 22, k)
    d = ImageDraw.Draw(img)
    u = k * SS
    for r, c in ((11, C["gold"]), (9.6, C["ink"]), (8.2, C["gold"])):
        d.polygon([(11 * u, (11 - r) * u), ((11 + r) * u, 11 * u), (11 * u, (11 + r) * u), ((11 - r) * u, 11 * u)], fill=c)
    return down(img, k)


def ring(k, c, kind):
    """The mark under a body, a circle the client lays flat (stretched: 24 dots is enough):
    solid for oneself, dashed for an ally, double for a foe (shape as well as colour)."""
    side = 24
    img = canvas(side, side, k)
    d = ImageDraw.Draw(img)
    u = k * SS

    def circle(inset, width):
        d.ellipse([inset * u, inset * u, (side - inset) * u - 1, (side - inset) * u - 1], outline=c, width=round(width * u))

    if kind == "double":
        circle(0, 1.25)
        circle(2.5, 1.25)
    else:
        circle(0, 1.75)
    if kind == "dashed":
        for i in range(12):
            a = math.radians(i * 30)
            x, y = side / 2 * u + math.cos(a) * side * u, side / 2 * u + math.sin(a) * side * u
            b = math.radians(i * 30 + 11)
            x2, y2 = side / 2 * u + math.cos(b) * side * u, side / 2 * u + math.sin(b) * side * u
            d.polygon([(side / 2 * u, side / 2 * u), (x, y), (x2, y2)], fill=CLEAR)
    return down(img, k)


def tip(k):
    """The pointer of a tooltip, upward: a bronze line round the tooltip's own ground."""
    img = canvas(6, 5, k)
    d = ImageDraw.Draw(img)
    u = k * SS
    d.polygon([(0, 5 * u), (3 * u, 0), (6 * u, 5 * u)], fill=C["bronze"])
    d.polygon([(1.4 * u, 5 * u), (3 * u, 1.9 * u), (4.6 * u, 5 * u)], fill=C["tooltip"])
    return down(img, k)


def cursor(k, drag=False):
    img = canvas(16, 24, k)
    d = ImageDraw.Draw(img)
    u = k * SS

    def poly(pts, c):
        d.polygon([(x * u, y * u) for x, y in pts], fill=c)

    def rect(x0, y0, x1, y1, c, r):
        d.rounded_rectangle([x0 * u, y0 * u, x1 * u - 1, y1 * u - 1], radius=r * u, fill=c)

    if not drag:
        poly([(1, 1), (1, 17.5), (5, 13.8), (7.8, 20.3), (10.6, 19.1), (7.8, 12.8), (13, 12.8)], C["oak_deep"])
        poly([(2.2, 3.6), (2.2, 14.8), (5.3, 11.9), (8.4, 18.8), (9.2, 18.4), (6.2, 11.7), (10.3, 11.7)], C["bone"])
    else:
        # A closed hand.
        for x in (3, 6, 9):
            rect(x, 5, x + 3, 11, C["oak_deep"], 1.5)
            rect(x + 0.6, 5.6, x + 2.4, 11, C["bone"], 0.9)
        rect(2, 8, 14, 21, C["oak_deep"], 3)
        rect(2.7, 8.7, 13.3, 20.3, C["bone"], 2.4)
    return down(img, k)


# ---------------------------------------------------------------- the list
# name: (picture, nine-slice insets in dots: left, top, right, bottom). A picture is an
# image (one file) or a function of the density (four files).
PLATE_RINGS = [C["oak_deep"], C["oak_line"]]
WELL_RINGS = [C["pit"], C["oak_line"]]
PIECES = {
    # Wood: what holds your things.
    "window": (window(), [3, 4, 3, 3]),
    "window_bar": (rows(Image.new("RGBA", (8, 8), C["oak_deep"]), 7, 8, C["bronze_lo"], 0), [0, 0, 0, 1]),
    "tab": (tab(C["oak"], C["oak_line"]), [1, 1, 1, 0]),
    "tab_on": (tab(C["paper"], C["bronze"]), [1, 1, 1, 0]),
    "plate": (box(8, 8, PLATE_RINGS, C["plate"]), [2, 2, 2, 2]),
    "well": (box(8, 8, WELL_RINGS, C["oak_deep"]), [2, 2, 2, 2]),
    "tooltip": (box(8, 8, [C["oak_deep"], C["bronze"]], C["tooltip"]), [2, 2, 2, 2]),
    "tooltip_tip": (tip, [0, 0, 0, 0]),
    "tooltip_tip_right": (turned(tip, 1), [0, 0, 0, 0]),
    "tooltip_tip_down": (turned(tip, 2), [0, 0, 0, 0]),
    "tooltip_tip_left": (turned(tip, 3), [0, 0, 0, 0]),
    "toast": (cols(Image.new("RGBA", (8, 8), C["plate"]), 0, 2, C["bronze"]), [2, 0, 0, 0]),
    "tag": (box(8, 8, [C["oak_deep"]], C["plate"]), [1, 1, 1, 1]),
    "tag_ally": (box(8, 8, [C["ally"]], C["plate"]), [1, 1, 1, 1]),
    "chip_good": (box(8, 8, [C["oak_deep"], C["good_lo"]], C["plate"]), [2, 2, 2, 2]),
    "chip_bad": (box(8, 8, [C["oak_deep"], C["foe"]], C["plate"]), [2, 2, 2, 2]),
    "row_on": (cols(Image.new("RGBA", (8, 8), C["row_on"]), 0, 2, C["gold"]), [2, 0, 0, 0]),
    # Buttons.
    "button": (button(C["oak_rise"], C["bronze_lo"], C["rise_top"]), [2, 3, 2, 2]),
    "button_hot": (button(C["hot"], C["bronze"], C["hot_top"]), [2, 3, 2, 2]),
    "button_down": (button(C["oak_deep"], C["bronze"], C["pit"]), [2, 3, 2, 2]),
    "button_off": (button(C["off_fill"], C["off_line"]), [2, 2, 2, 2]),
    "button_lead": (button_lead(C["gold"], foot=C["gold_foot"]), [2, 2, 2, 4]),
    "button_lead_hot": (button_lead(C["gold_hot"], foot=C["gold_foot"]), [2, 2, 2, 4]),
    "button_lead_down": (button_lead(C["gold_foot"], lip=C["bronze"]), [2, 4, 2, 2]),
    "button_lead_off": (button_lead(C["lead_off"], line=C["lead_off_line"]), [2, 2, 2, 2]),
    "focus_ring": (box(8, 8, [None, C["gold"]], CLEAR), [2, 2, 2, 2]),
    "seg": (box(8, 8, [C["oak_deep"]], C["oak_rise"]), [1, 1, 1, 1]),
    "seg_on": (box(8, 8, [C["bronze"]], C["paper"]), [1, 1, 1, 1]),
    "step": (box(8, 8, [C["oak_line"]], C["oak"]), [1, 1, 1, 1]),
    "step_on": (box(8, 8, [C["bronze_lo"]], C["gold"]), [1, 1, 1, 1]),
    "step_done": (box(8, 8, [C["bronze"]], C["oak_rise"]), [1, 1, 1, 1]),
    "keycap": (keycap(C["paper"], C["ink"], C["paper_edge"]), [2, 2, 2, 3]),
    "keycap_dark": (keycap(C["oak"], C["oak_deep"], C["oak_deep"]), [2, 2, 2, 3]),
    # Fields and choices.
    "field": (box(8, 8, WELL_RINGS, C["oak_deep"]), [2, 2, 2, 2]),
    "field_focus": (box(8, 8, [C["gold"], C["bronze_lo"]], C["oak_deep"]), [2, 2, 2, 2]),
    "check_off": (check(C["oak_deep"], C["oak_line"]), [0, 0, 0, 0]),
    "check_on": (lambda k: check(C["oak_deep"], C["bronze"], C["bone"], k), [0, 0, 0, 0]),
    "check_off_paper": (check(C["paper_shade"], C["ink"]), [0, 0, 0, 0]),
    "check_on_paper": (lambda k: check(C["paper_shade"], C["ink"], C["ink"], k), [0, 0, 0, 0]),
    "pip": (box(14, 7, [C["pit"]], C["oak_deep"]), [0, 0, 0, 0]),
    "pip_on": (box(14, 7, [C["pit"]], C["gold"]), [0, 0, 0, 0]),
    "slider_rail": (box(8, 8, [C["pit"]], C["oak_deep"]), [1, 1, 1, 1]),
    "slider_knob": (button(C["oak_rise"], C["bronze"], C["rise_top"]), [2, 3, 2, 2]),
    "scroll_rail": (box(8, 8, [C["pit"]], C["oak_deep"]), [1, 1, 1, 1]),
    "scroll_knob": (box(8, 8, [C["oak_deep"], C["bronze_lo"]], C["oak_rise"]), [2, 2, 2, 2]),
    # Bars.
    "bar_track": (box(8, 8, [C["pit"]], C["oak_deep"]), [1, 1, 1, 1]),
    "bar_track_paper": (box(8, 8, [C["ink_dim"]], C["bar_paper"]), [1, 1, 1, 1]),
    "bar_fill": (Image.new("RGBA", (4, 4), WHITE), [0, 0, 0, 0]),
    "bar_tick": (Image.new("RGBA", (1, 4), C["bone"]), [0, 0, 0, 0]),
    # Cells, slots, portraits.
    "cell": (box(12, 12, [C["oak_deep"], C["bronze_lo"], C["pit"]], C["oak_deep"]), [3, 3, 3, 3]),
    "cell_locked": (box(12, 12, [C["oak_deep"], C["off_line"], C["pit"]], C["oak_deep"]), [3, 3, 3, 3]),
    "cell_next": (box(12, 12, [C["oak_deep"], C["gold"], C["pit"]], C["oak_deep"]), [3, 3, 3, 3]),
    "cell_new": (box(12, 12, [C["gold"], C["gold"], C["bronze_hi"]], C["oak_deep"]), [3, 3, 3, 3]),
    "slot": (box(12, 12, WELL_RINGS, C["oak_deep"]), [2, 2, 2, 2]),
    "slot_hot": (box(12, 12, [C["pit"], C["bronze"]], C["oak_deep"]), [2, 2, 2, 2]),
    "slot_picked": (box(12, 12, [C["gold"], C["bronze_lo"]], C["oak_deep"]), [2, 2, 2, 2]),
    "slot_worn": (box(12, 12, [C["good"], C["good_lo"]], C["oak_deep"]), [2, 2, 2, 2]),
    "slot_off": (box(12, 12, [C["pit"], C["off_line"]], C["off_fill"]), [2, 2, 2, 2]),
    "portrait_frame": (box(12, 12, [C["oak_deep"], C["bronze"], C["bronze_lo"]], C["oak"]), [3, 3, 3, 3]),
    "portrait_foe": (box(12, 12, [C["oak_deep"], C["foe"], C["foe_lo"]], C["oak"]), [3, 3, 3, 3]),
    # Paper: the game speaking.
    "paper": (box(12, 12, [C["ink"], C["paper"], C["paper_edge"]], C["paper"]), [3, 3, 3, 3]),
    "paper_inset": (box(8, 8, [C["paper_edge"]], C["paper_shade"]), [1, 1, 1, 1]),
    "stud": (box(5, 5, [C["bronze_lo"]], C["bronze"]), [0, 0, 0, 0]),
    "row_on_paper": (cols(Image.new("RGBA", (8, 8), C["paper_shade"]), 0, 2, C["ink_red"]), [2, 0, 0, 0]),
    # Marks.
    "lock": (mark("lock", 16, C["off"]), [0, 0, 0, 0]),
    "mark_done": (mark("check", 12, C["good"], 1.0), [0, 0, 0, 0]),
    "mark_here": (mark("pin", 10, WHITE), [0, 0, 0, 0]),
    "mark_new": (lambda k: disc(k, 12, C["bronze_lo"], C["gold"], GLYPHS["star"], C["bronze_lo"], 2.4), [0, 0, 0, 0]),
    "mark_taken": (lambda k: disc(k, 12, C["foe_lo"], C["bad"], GLYPHS["x"], C["bone"], 3.0), [0, 0, 0, 0]),
    "mark_worn": (lambda k: disc(k, 12, C["good_lo"], C["good"], GLYPHS["check"], C["oak_deep"], 2.6), [0, 0, 0, 0]),
    "waypoint": (waypoint, [0, 0, 0, 0]),
    "edge_arrow": (mark("chev", 16, C["gold"]), [0, 0, 0, 0]),
    "edge_arrow_down": (turned(mark("chev", 16, C["gold"]), 1), [0, 0, 0, 0]),
    "edge_arrow_left": (turned(mark("chev", 16, C["gold"]), 2), [0, 0, 0, 0]),
    "edge_arrow_up": (turned(mark("chev", 16, C["gold"]), 3), [0, 0, 0, 0]),
    "ring_self": (lambda k: ring(k, C["gold"], "solid"), [0, 0, 0, 0]),
    "ring_ally": (lambda k: ring(k, C["mp"], "dashed"), [0, 0, 0, 0]),
    "ring_foe": (lambda k: ring(k, C["bad"], "double"), [0, 0, 0, 0]),
    "coin_gold": (lambda k: coin(k, C["gold"], C["bronze_lo"]), [0, 0, 0, 0]),
    "coin_silver": (lambda k: coin(k, C["silver"], C["silver_lo"]), [0, 0, 0, 0]),
    "cursor": (cursor, [0, 0, 0, 0]),
    "cursor_drag": (lambda k: cursor(k, True), [0, 0, 0, 0]),
}
# The silhouette of what goes in an empty place of the equipment (gm-content `Place`).
for place in ("weapon", "off", "armour", "head", "legs", "accessory"):
    PIECES[f"slot_ghost_{place}"] = (mark(place, 24, C["ghost"], 2.0), [0, 0, 0, 0])


def linear(v):
    """An sRGB channel (0 to 255) in linear light: what a vertex colour is."""
    c = v / 255
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def write_rust():
    out = [
        "//! The palette as constants (LOOK.md 2.1): written by scripts/dev/skin-gen.py from",
        "//! assets/content/ui/palette.toml, in linear light with straight alpha, as the HUD's",
        "//! shader counts. Do not edit: change the table and run the script (a test in",
        "//! `theme` holds this file to the table).",
        "#![allow(dead_code)]",
        "",
    ]
    for name, (r, g, b, a) in C.items():
        vals = ", ".join(f"{linear(v):.5f}" for v in (r, g, b)) + f", {a / 255:.5f}"
        out.append(f"pub const {name.upper()}: [f32; 4] = [{vals}];")
    with open(RUST, "w") as f:
        f.write("\n".join(out) + "\n")


def main():
    write_rust()
    lines = [
        "# The skin (LOOK.md 2): the faces the tool rasterises and the pieces of the toolkit, each a",
        "# PNG beside this file with its nine-slice insets in dots (left, top, right, bottom).",
        "# `name.png` is the piece at one texel a dot; a piece with a slope or a curve has",
        "# `name@2x.png`, `@3x` and `@4x` too, drawn finer for the atlases of the larger UI scales (a",
        "# piece of straight lines is enlarged without a loss). scripts/dev/skin-gen.py wrote this",
        "# file and the pictures from palette.toml: change the script or the palette, not these.",
        "",
    ]
    for name, file, size in FONTS:
        lines += [f"[font.{name}]", f'file = "{file}"', f"size = {size}", ""]
    written = set()
    for name, (picture, inset) in PIECES.items():
        if callable(picture):
            for k in DENSITIES:
                file = f"{name}.png" if k == 1 else f"{name}@{k}x.png"
                picture(k).save(os.path.join(OUT, file), optimize=True)
                written.add(file)
        else:
            picture.save(os.path.join(OUT, f"{name}.png"), optimize=True)
            written.add(f"{name}.png")
        lines += [f"[piece.{name}]", f'file = "{name}.png"']
        if any(inset):
            lines.append(f"inset = [{', '.join(str(v) for v in inset)}]")
        lines.append("")
    with open(os.path.join(OUT, "skin.toml"), "w") as f:
        f.write("\n".join(lines))
    icons = os.path.join(OUT, "..", "icons")
    for kind, shapes in KINDS.items():
        for k in DENSITIES:
            file = f"kind_{kind}.png" if k == 1 else f"kind_{kind}@{k}x.png"
            glyph(shapes, 32, k, C["bone"], 6.0).save(os.path.join(icons, file), optimize=True)
    stale = sorted(f for f in os.listdir(OUT) if f.endswith(".png") and f not in written)
    for f in stale:
        os.remove(os.path.join(OUT, f))
    print(f"skin: {len(PIECES)} pieces in {len(written)} files written to {OUT}; {len(stale)} stale pictures removed")
    print("pieces: " + " ".join(PIECES))
    print("kinds (icons): " + " ".join(KINDS))


main()
