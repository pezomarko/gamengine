#!/usr/bin/env python3
"""The icons of abilities, statuses, the things used with a key and the six elements
(CONTENT.md 8): painted by an image model from a committed table of prompts and seeds, drawn
flat by this script, or given (the element pictures), and written at the four densities the
icon sheets and the atlas are built from.

    scripts/art/icons-gen.py paint KEY...     ask the model for these rows again (their seed
                                              and words as the table has them) and file the
                                              masters; `--missing`: every painted row without
                                              a master; `--raw DIR` keeps what came back, and
                                              with `--again` files the masters from what DIR
                                              kept, asking nobody
    scripts/art/icons-gen.py build            every row of the table at 32, 64, 96 and 128
                                              pixels beside it (`<key>.png`, `@2x`, `@3x`,
                                              `@4x`), from the masters and the shapes
    scripts/art/icons-gen.py contact FILE     the contact sheet: every icon at 64 pixels with
                                              its key, grouped by kind, for a person to accept
                                              or send back

The table is `assets/content/icons/PROMPTS.toml`; a master is `assets/content/icons/src/
<key>.png`, 128 pixels square. To remake one icon: change its `seed` (or its `motif`) in the
table, `paint KEY`, `build`, look at `contact`, then `gm-tools content build`. To replace one by
hand: put a 128-pixel PNG at its master's path and `build`. A row may also say `place = 0.9`
(a painted picture drawn at that share of the square in its lower right, for a motif that will
not keep out of the upper left corner, where a cell writes its key), and a `given` row `fade`
(how many of the master's pixels at the edge go into the ground's colour, 10 unless said).

`paint` needs a Google AI Studio key ($GEMINI_API_KEY, else ~/google-ai-studio-api-key) and
sends nothing but the table's style, the reference pictures it names and the row's motif words.
`build` and `contact` need Pillow only; the same masters give the same bytes.
"""
import argparse
import base64
import io
import json
import os
import sys
import time
import tomllib
import urllib.error
import urllib.request
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFont

sys.path.insert(0, str(Path(__file__).resolve().parent))
from glyphs import glyph  # noqa: E402  (the path is set above)

ROOT = Path(__file__).resolve().parents[2]
ICONS = ROOT / "assets/content/icons"
MASTERS = ICONS / "src"
TABLE = ICONS / "PROMPTS.toml"
PALETTE = ROOT / "assets/content/ui/palette.toml"
API = "https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent"
MASTER = 128
ICON = 32  # dots (gm-model's `atlas::ICON`)
DENSITIES = (1, 2, 3, 4)
# The ground every icon stands on: the mockups' cell, dark and warm.
GROUND = (28, 20, 16)
GROUND_LIT = (74, 58, 44)
KINDS = ("element", "skill", "attack", "second", "guard", "spell", "signature", "item", "status")


def table():
    with open(TABLE, "rb") as f:
        doc = tomllib.load(f)
    seen = set()
    for row in doc["icon"]:
        if row["key"] in seen:
            sys.exit(f"PROMPTS.toml: two rows are `{row['key']}`")
        seen.add(row["key"])
        if row["kind"] not in KINDS:
            sys.exit(f"PROMPTS.toml: `{row['key']}` is of no kind this script knows: {row['kind']}")
        if sum(k in row for k in ("motif", "shapes", "given")) != 1:
            sys.exit(f"PROMPTS.toml: `{row['key']}` wants a motif, shapes or `given`, one of the three")
    return doc


def palette(name):
    with open(PALETTE, "rb") as f:
        h = tomllib.load(f)[name].lstrip("#")
    return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))


def lum(rgb):
    return 0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2]


# ---------------------------------------------------------------- painted: the model
def api_key():
    key = os.environ.get("GEMINI_API_KEY")
    if key:
        return key.strip()
    path = Path.home() / "google-ai-studio-api-key"
    if path.is_file():
        return path.read_text().strip()
    sys.exit("no API key: set GEMINI_API_KEY or create ~/google-ai-studio-api-key")


def reference(name):
    """A reference picture as the model is sent it: its master, without the frame its own
    maker drew round it (a framed reference makes framed icons)."""
    img = Image.open(MASTERS / f"{name}.png").convert("RGB")
    img = trimmed(img) or img
    out = io.BytesIO()
    img.save(out, "PNG")
    return base64.b64encode(out.getvalue()).decode()


def ask(doc, row, tries=4):
    """What the model paints for a row: an image, or the reason there is none."""
    parts = [{"inline_data": {"mime_type": "image/png", "data": reference(r)}} for r in doc["references"]]
    parts.append({"text": doc["style"].strip() + " " + row["motif"]})
    body = {
        "contents": [{"role": "user", "parts": parts}],
        "generationConfig": {"responseModalities": ["IMAGE"], "seed": row["seed"]},
    }
    req = urllib.request.Request(
        API.format(model=doc["model"]),
        data=json.dumps(body).encode(),
        headers={"x-goog-api-key": api_key(), "Content-Type": "application/json"},
        method="POST",
    )
    why = "nothing came back"
    for attempt in range(tries):
        try:
            with urllib.request.urlopen(req, timeout=300) as resp:
                answer = json.load(resp)
            for part in answer["candidates"][0].get("content", {}).get("parts", []):
                data = part.get("inlineData") or part.get("inline_data")
                if data:
                    return Image.open(io.BytesIO(base64.b64decode(data["data"]))).convert("RGB"), ""
            why = "the answer holds no image"
        except urllib.error.HTTPError as e:
            why = f"HTTP {e.code}: {e.read()[:200].decode(errors='replace')}"
        except (urllib.error.URLError, TimeoutError, KeyError, IndexError, OSError) as e:
            why = f"{type(e).__name__}: {e}"
        time.sleep(3 * (attempt + 1))
    return None, why


def trimmed(img, corners=False):
    """The picture without the frame a model likes to draw: the largest centred square whose
    edge is dark all round. `None` when no such square is found within a fifth of the side
    (a light ground: the row is painted again)."""
    side = min(img.size)
    img = img.crop(((img.width - side) // 2, (img.height - side) // 2, (img.width + side) // 2, (img.height + side) // 2))
    small = img.resize((200, 200), Image.BOX)
    px = small.load()
    for inset in range(0, 40):
        lo, hi = inset, 199 - inset
        ring = [px[x, y] for x in range(lo, hi + 1) for y in (lo, lo + 1, hi - 1, hi)]
        ring += [px[x, y] for y in range(lo, hi + 1) for x in (lo, lo + 1, hi - 1, hi)]
        lums = sorted(lum(p) for p in ring)
        # Dark all round: the brightest tenth of the edge may be the motif reaching it.
        # `corners`: the four corners must be dark too (a rounded frame leaves light ones;
        # asked of a given picture, not of a painted one, whose motif may run off a corner).
        at = max(lum(px[x, y]) for x in (lo, lo + 1, hi - 1, hi) for y in (lo, lo + 1, hi - 1, hi))
        if lums[int(len(lums) * 0.9)] < 62 and sum(lums) / len(lums) < 48 and (at < 62 or not corners):
            cut = round(inset / 200 * side)
            return img.crop((cut, cut, side - cut, side - cut))
    return None


def master_of(img):
    """A trimmed picture as a master: 128 pixels, a dim one lifted until its lights are
    light (a motif painted in the ground's own browns is not read at 38 dots), its edge
    drawn into the ground's colour so that every icon meets its cell the same way."""
    img = img.resize((MASTER, MASTER), Image.LANCZOS)
    rgb = img.tobytes()
    lights = sorted(max(rgb[i:i + 3]) for i in range(0, len(rgb), 3))[int(MASTER * MASTER * 0.97)]
    if 0 < lights < 215:
        gain = min(1.5, 215 / lights)
        img = img.point(lambda v: min(255, round(v * gain)))
    return edged(img)


def edged(img, fade=10):
    """A 128 pixel picture with its edge drawn into the ground's colour."""
    edge = Image.new("L", (MASTER, MASTER), 0)
    d = ImageDraw.Draw(edge)
    for i in range(fade):
        d.rectangle([i, i, MASTER - 1 - i, MASTER - 1 - i], outline=round(255 * (1 - i / fade) ** 2 * 0.85))
    return Image.composite(Image.new("RGB", (MASTER, MASTER), GROUND), img, edge)


def placed(img, share):
    """The picture at `share` of its size in the lower right of the square, its upper and
    left edges feathered into its own ground: for a motif that will not stay out of the upper
    left corner, where a cell writes its key."""
    side = img.width
    small = round(side * share)
    part = img.resize((small, small), Image.LANCZOS)
    feather = max(1, small // 6)
    top = Image.new("L", (small, small), 255)
    top.paste(Image.linear_gradient("L").resize((small, feather), Image.BILINEAR), (0, 0))
    mask = ImageChops.darker(top, top.transpose(Image.TRANSPOSE))
    # The room made is of the picture's own ground: the middle colour of its edge.
    edge = [img.getpixel((x, y)) for x in range(0, side, 8) for y in (2, side - 3)]
    edge += [img.getpixel((x, y)) for y in range(0, side, 8) for x in (2, side - 3)]
    own = tuple(sorted(p[i] for p in edge)[len(edge) // 2] for i in range(3))
    out = Image.new("RGB", (side, side), own)
    out.paste(part, (side - small, side - small), mask)
    return out


def paint(args):
    doc = table()
    rows = [r for r in doc["icon"] if "motif" in r]
    if args.missing:
        rows = [r for r in rows if not (MASTERS / f"{r['key']}.png").is_file()]
    else:
        wanted = set(args.keys)
        unknown = wanted - {r["key"] for r in rows}
        if unknown:
            sys.exit(f"no painted row is {sorted(unknown)}")
        rows = [r for r in rows if r["key"] in wanted]
    MASTERS.mkdir(exist_ok=True)
    raw = Path(args.raw) if args.raw else None
    if raw:
        raw.mkdir(parents=True, exist_ok=True)
    failed = []
    for row in rows:
        kept = raw / f"{row['key']}-seed{row['seed']}.png" if raw else None
        if args.again:
            # What the model returned for this row and seed, kept by an earlier `--raw`.
            if not kept or not kept.is_file():
                failed.append(f"{row['key']}: no kept picture of seed {row['seed']} in {raw}")
                continue
            img = Image.open(kept).convert("RGB")
        else:
            img, why = ask(doc, row)
            if img is None:
                failed.append(f"{row['key']}: {why}")
                continue
            if kept:
                img.save(kept)
        cut = trimmed(img)
        if cut is None:
            failed.append(f"{row['key']}: seed {row['seed']} came on a light ground or in a frame too wide to trim")
            continue
        if "place" in row:
            cut = placed(cut, row["place"])
        master_of(cut).save(MASTERS / f"{row['key']}.png", optimize=True)
        print(f"painted {row['key']} (seed {row['seed']})", flush=True)
    for f in failed:
        print(f"NOT painted: {f}", flush=True)
    return 1 if failed else 0


# ---------------------------------------------------------------- the four densities
def rim(img, k, colour):
    """A line a dot wide round the picture, and a dark hairline inside it."""
    d = ImageDraw.Draw(img)
    for i in range(k):
        d.rectangle([i, i, img.width - 1 - i, img.height - 1 - i], outline=colour)
    d.rectangle([k, k, img.width - 1 - k, img.height - 1 - k], outline=(12, 9, 7))
    return img


def flat_ground(side):
    """The ground of a flat icon: the cell's warm dark, lit behind the mark."""
    big = Image.new("RGB", (64, 64), GROUND)
    px = big.load()
    for y in range(64):
        for x in range(64):
            t = min(1.0, (((x - 32) / 32) ** 2 + ((y - 27) / 32) ** 2) ** 0.5 / 0.8)
            px[x, y] = tuple(round(GROUND_LIT[i] * (1 - t) + GROUND[i] * t) for i in range(3))
    return big.resize((side, side), Image.BICUBIC)


def flat(row, k):
    side = ICON * k
    img = flat_ground(side).convert("RGBA")
    # The shapes in the table's order, a run of marks or a run of cuts at a time: marks are
    # laid on, cuts take away what lies under them (so a mark after a cut stands in the
    # hole: the eyes in a hood).
    mark = Image.new("L", (side, side), 0)
    runs = []
    for shape in row["shapes"]:
        cut = shape[0].startswith("cut")
        one = [shape[0].removeprefix("cut") or "fill", *shape[1:]] if cut else shape
        if runs and runs[-1][0] == cut:
            runs[-1][1].append(one)
        else:
            runs.append((cut, [one]))
    for cut, shapes in runs:
        alpha = glyph(shapes, ICON, k, (255, 255, 255, 255), 5.0).getchannel("A")
        mark = Image.composite(Image.new("L", mark.size, 0 if cut else 255), mark, alpha)
    # A soft shadow under and to the right, then the mark in bone (or in the palette's colour
    # the row names as `mark`: venom is a green drop beside bleeding's).
    shadow = Image.new("RGBA", (side, side), (0, 0, 0, 0))
    shadow.paste((10, 7, 5, 150), (k, k), mark)
    img.alpha_composite(shadow)
    bone = Image.new("RGBA", (side, side), palette(row.get("mark", "bone")) + (255,))
    img.paste(bone, (0, 0), mark)
    return img.convert("RGB")


def picture(row, k):
    """A row's icon at `k` texels a dot, or `None` when a painted row has no master yet."""
    side = ICON * k
    if "shapes" in row:
        img = flat(row, k)
        if row["kind"] == "status":
            return rim(img, k, palette("bad" if row.get("harm") else "good"))
        return rim(img, k, palette(row["element"])) if "element" in row else img
    path = MASTERS / f"{row['key']}.png"
    if not path.is_file():
        return None
    img = Image.open(path).convert("RGB")
    if img.size != (MASTER, MASTER):
        sys.exit(f"{path}: a master is {MASTER} x {MASTER}, this is {img.width} x {img.height}")
    if row.get("given"):
        # A picture made elsewhere and kept as it came, but for the frame its maker drew
        # round it, which would stand inside a cell's own frame: a hard one is cut off.
        # Its edge then goes into the ground's colour as a painted master's does.
        img = edged((trimmed(img, corners=True) or img).resize((MASTER, MASTER), Image.LANCZOS), row.get("fade", 10))
    img = img if side == MASTER else img.resize((side, side), Image.LANCZOS)
    return rim(img, k, palette(row["element"])) if "element" in row else img


def build(_args):
    doc = table()
    missing = []
    for row in doc["icon"]:
        for k in DENSITIES:
            img = picture(row, k)
            if img is None:
                missing.append(row["key"])
                break
            name = f"{row['key']}.png" if k == 1 else f"{row['key']}@{k}x.png"
            img.save(ICONS / name, optimize=True)
    print(f"icons: {len(doc['icon']) - len(missing)} rows written at {len(DENSITIES)} densities to {ICONS}")
    if missing:
        print("no master yet (run `paint --missing`): " + " ".join(missing))
    return 1 if missing else 0


def contact(args):
    doc = table()
    font = ImageFont.truetype(str(ROOT / "assets/content/ui/fira_sans_medium.ttf"), 13)
    head = ImageFont.truetype(str(ROOT / "assets/content/ui/fira_sans_medium.ttf"), 20)
    cols, cw, ch = 12, 132, 100
    groups = [(kind, [r for r in doc["icon"] if r["kind"] == kind]) for kind in KINDS]
    groups = [(k, rows) for k, rows in groups if rows]
    height = sum(40 + ((len(rows) + cols - 1) // cols) * ch for _, rows in groups) + 16
    sheet = Image.new("RGB", (cols * cw + 24, height), palette("oak"))
    d = ImageDraw.Draw(sheet)
    y = 8
    for kind, rows in groups:
        d.text((12, y + 6), f"{kind}  ({len(rows)})", font=head, fill=palette("gold"))
        y += 40
        for i, row in enumerate(rows):
            x, cy = 12 + (i % cols) * cw, y + (i // cols) * ch
            # In a cell's frame, at 64 pixels: 32 dots at the scale of a 1080p frame.
            d.rectangle([x + 30, cy, x + 30 + 71, cy + 71], fill=palette("oak_deep"), outline=palette("bronze_lo"))
            img = picture(row, 2)
            if img is not None:
                sheet.paste(img, (x + 34, cy + 4))
            key = row["key"]
            w = d.textlength(key, font=font)
            d.text((x + 66 - w / 2, cy + 76), key, font=font, fill=palette("bone"))
        y += ((len(rows) + cols - 1) // cols) * ch
    Path(args.file).parent.mkdir(parents=True, exist_ok=True)
    sheet.save(args.file)
    print(f"contact sheet: {args.file} ({sheet.width} x {sheet.height}, {sum(len(r) for _, r in groups)} icons)")
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    p = sub.add_parser("paint")
    p.add_argument("keys", nargs="*")
    p.add_argument("--missing", action="store_true")
    p.add_argument("--raw")
    p.add_argument("--again", action="store_true")
    sub.add_parser("build")
    c = sub.add_parser("contact")
    c.add_argument("file")
    args = ap.parse_args()
    sys.exit({"paint": paint, "build": build, "contact": contact}[args.cmd](args))


if __name__ == "__main__":
    main()
