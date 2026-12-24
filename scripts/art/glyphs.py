"""Flat marks drawn by script (LOOK.md 2.5, CONTENT.md 8): shapes given as SVG paths in a
24-unit square, drawn many times larger and averaged down. The skin's pieces
(`scripts/dev/skin-gen.py`) and the flat icons (`scripts/art/icons-gen.py`) share it.

A shape is `("fill", d)` a filled path, `("stroke", d, width)` a line with round ends, or
`("ring", cx, cy, r, width)` a circle's line; `d` is an SVG path of M L H V C A Z.
"""
import math
import re

from PIL import Image, ImageDraw

# A picture with slopes is drawn this many times larger and averaged down.
SS = 8
CLEAR = (0, 0, 0, 0)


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
