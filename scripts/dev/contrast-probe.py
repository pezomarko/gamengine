#!/usr/bin/env python3
"""The contrast probe (CLIENT.md 9): what a layout test cannot see, measured on the picture.

A `shot NAME` of a UI script leaves `NAME.png` and `NAME.seen.tsv`, the record of the frame:
a line for everything the interface drew (kind, id, x, y, w, h, style, ground, off, picked,
text; pixels). For each thing with words this reads the pixels inside its rectangle, takes
the commonest colour for the ground and the colour furthest from it that enough pixels have
for the ink, and gives WCAG's contrast of the two. It sees what the recorder's own measure
(`ui/tests.rs`, `contrasts`) cannot: words over the world, over a picture, over a plate that
lets the sky through, and a piece drawn in a colour nobody meant.

    scripts/dev/contrast-probe.py SHOT.png [SHOT.png ...] [--least 4.5] [--scale N] [--all]

A line for every text under `--least` (`--all`: for every text), a line a picture with its
count, and exit 1 when there was one. The measure is of pixels: a text half over a bright
wall and half over a dark one is judged against the commoner of the two. Needs Pillow.
"""
import csv
import sys

from PIL import Image

WORDED = {"Label", "Button", "Check", "Row", "Cell", "Field", "Slider"}


def linear(v):
    v /= 255.0
    return v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4


def luminance(rgb):
    r, g, b = (linear(c) for c in rgb)
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def contrast(a, b):
    la, lb = luminance(a), luminance(b)
    return (max(la, lb) + 0.05) / (min(la, lb) + 0.05)


def probe(img, rect, scale):
    """(contrast, ground, ink) of the words in `rect`, or None when it holds no words."""
    x, y, w, h = rect
    # A widget's frame is not its words: two dots in from every side where there is room.
    pad = 2 * scale if min(w, h) > 10 * scale else 0
    box = (
        max(0, int(x + pad)),
        max(0, int(y + pad)),
        min(img.width, int(x + w - pad)),
        min(img.height, int(y + h - pad)),
    )
    if box[2] - box[0] < 2 or box[3] - box[1] < 2:
        return None
    raw = img.crop(box).tobytes()
    px = [tuple(raw[i : i + 3]) for i in range(0, len(raw), 3)]
    bins = {}
    for p in px:
        bins.setdefault((p[0] >> 4, p[1] >> 4, p[2] >> 4), []).append(p)
    mean = lambda ps: tuple(sum(c[i] for c in ps) // len(ps) for i in range(3))
    ground = mean(max(bins.values(), key=len))
    # The ink: of the colours enough pixels have (a glyph's core: a minus sign in a button
    # is eight pixels of a thousand), the one furthest from the ground. A bright stud or a
    # line inside the rectangle passes for ink: the probe errs towards a text being legible.
    least = max(4, len(px) // 250)
    inks = [mean(ps) for ps in bins.values() if len(ps) >= least]
    ink = max(inks, key=lambda c: contrast(c, ground))
    c = contrast(ink, ground)
    return (c, ground, ink) if c > 1.05 else None


def main():
    args = sys.argv[1:]
    least, scale, show_all, shots = 4.5, None, False, []
    while args:
        a = args.pop(0)
        if a == "--least":
            least = float(args.pop(0))
        elif a == "--scale":
            scale = int(args.pop(0))
        elif a == "--all":
            show_all = True
        else:
            shots.append(a)
    if not shots:
        sys.exit(__doc__)
    failed = 0
    for shot in shots:
        img = Image.open(shot).convert("RGB")
        s = scale or (1 if img.height < 600 else 2 if img.height < 1300 else 3 if img.height < 1900 else 4)
        record = shot[: -len(".png")] + ".seen.tsv"
        try:
            rows = list(csv.DictReader(open(record, encoding="utf-8"), delimiter="\t", quoting=csv.QUOTE_NONE))
        except FileNotFoundError:
            print(f"{shot}: no record beside it ({record}): take the shot with a client that writes one")
            failed += 1
            continue
        low = 0
        for r in rows:
            if r["kind"] not in WORDED or not r["text"].strip():
                continue
            rect = tuple(float(r[k]) for k in ("x", "y", "w", "h"))
            # Two records describe a thing and are not words drawn: the body in a window
            # (the label "paperdoll") and a slot (a row as tall as it is wide: its record
            # says what is in it, "head: nothing"; what is drawn is a picture).
            if r["text"] == "paperdoll" or (r["kind"] == "Row" and rect[2] < 3 * rect[3]):
                continue
            got = probe(img, rect, s)
            if got is None:
                continue
            c, ground, ink = got
            bad = c < least
            low += bad
            if bad or show_all:
                mark = "low " if bad else "ok  "
                name = ("#" + r["id"]) if r["id"] else r["kind"].lower()
                print(f"{mark} {c:5.2f}  {name:28} {r['text'][:40]!r:44} ink {ink} on {ground}")
        print(f"{shot}: {len(rows)} things on the record, {low} under {least}:1")
        failed += low
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
