#!/usr/bin/env python3
"""The concept pictures of the generated models (CONTENT.md 7.8): painted by an image model
from the committed table of words and seeds, cut out of their ground, filed at 512 pixels.

    scripts/art/gen3d/concept.py KEY... [--raw DIR]     paint these rows (again)
    scripts/art/gen3d/concept.py --missing              every row without a picture
    scripts/art/gen3d/concept.py --cut FILE KEY         file a picture somebody else made

Needs a Google AI Studio key ($GEMINI_API_KEY, else ~/google-ai-studio-api-key) and Pillow and
numpy. It sends the table's style and the row's motif and nothing else. `--raw DIR` keeps what
came back as it came (the cut is ours: flood from the picture's edge over the ground's colour).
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
from collections import deque
from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter

HERE = Path(__file__).resolve().parent
TABLE = HERE / "pieces.toml"
CONCEPTS = HERE / "concepts"
API = "https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent"
SIDE = 512
FILL = 0.82  # the object's longest side as a share of the picture's


def table():
    with open(TABLE, "rb") as f:
        doc = tomllib.load(f)
    seen = set()
    for row in doc["piece"]:
        if row["key"] in seen:
            sys.exit(f"pieces.toml: two rows are `{row['key']}`")
        seen.add(row["key"])
    return doc


def api_key():
    key = os.environ.get("GEMINI_API_KEY")
    if key:
        return key.strip()
    path = Path.home() / "google-ai-studio-api-key"
    if path.is_file():
        return path.read_text().strip()
    sys.exit("no API key: set GEMINI_API_KEY or create ~/google-ai-studio-api-key")


def ask(doc, row, tries=4):
    """What the model paints for a row: an image, or the reason there is none."""
    body = {
        "contents": [{"role": "user", "parts": [{"text": doc["style"].strip() + " " + row["motif"]}]}],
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


def cut(img, tolerance=26, holes=False):
    """The object without its ground: everything the picture's edge reaches over pixels
    near the ground's colour (the corners' median) is ground; with `holes`, so is every
    patch of that colour of two hundred pixels or more that the object encloses (the eye of
    a jug's handle: not for a thing whose own colour is the ground's). Then the object
    centred in a square of SIDE pixels, its longest side FILL of it, on nothing."""
    rgb = np.asarray(img.convert("RGB")).astype(np.int16)
    h, w, _ = rgb.shape
    corners = np.concatenate([rgb[:8, :8].reshape(-1, 3), rgb[:8, -8:].reshape(-1, 3),
                              rgb[-8:, :8].reshape(-1, 3), rgb[-8:, -8:].reshape(-1, 3)])
    ground = np.median(corners, axis=0)
    near = (np.abs(rgb - ground).max(axis=2) <= tolerance)
    out = np.zeros((h, w), bool)
    todo = deque()
    for x in range(w):
        todo.append((0, x)); todo.append((h - 1, x))
    for y in range(h):
        todo.append((y, 0)); todo.append((y, w - 1))
    while todo:
        y, x = todo.popleft()
        if y < 0 or x < 0 or y >= h or x >= w or out[y, x] or not near[y, x]:
            continue
        out[y, x] = True
        todo.extend(((y + 1, x), (y - 1, x), (y, x + 1), (y, x - 1)))
    if holes:
        seen = out.copy()
        for y0, x0 in zip(*np.nonzero(near & ~out)):
            if seen[y0, x0]:
                continue
            patch, todo = [], deque([(y0, x0)])
            while todo:
                y, x = todo.popleft()
                if y < 0 or x < 0 or y >= h or x >= w or seen[y, x] or not near[y, x]:
                    continue
                seen[y, x] = True
                patch.append((y, x))
                todo.extend(((y + 1, x), (y - 1, x), (y, x + 1), (y, x - 1)))
            if len(patch) >= 200 * (h * w) / (1024 * 1024):
                for y, x in patch:
                    out[y, x] = True
    alpha = Image.fromarray((~out * 255).astype(np.uint8))
    # A pixel of soft edge; specks the flood left alone are not the object.
    alpha = alpha.filter(ImageFilter.MinFilter(3)).filter(ImageFilter.GaussianBlur(0.8))
    box = alpha.point(lambda v: 255 if v > 128 else 0).getbbox()
    if box is None:
        return None
    rgba = img.convert("RGB").copy()
    rgba.putalpha(alpha)
    rgba = rgba.crop(box)
    scale = SIDE * FILL / max(rgba.size)
    rgba = rgba.resize((max(1, round(rgba.width * scale)), max(1, round(rgba.height * scale))), Image.LANCZOS)
    page = Image.new("RGBA", (SIDE, SIDE), (0, 0, 0, 0))
    page.paste(rgba, ((SIDE - rgba.width) // 2, (SIDE - rgba.height) // 2))
    return page


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("keys", nargs="*")
    ap.add_argument("--missing", action="store_true")
    ap.add_argument("--raw", type=Path)
    ap.add_argument("--cut", type=Path)
    args = ap.parse_args()
    doc = table()
    rows = {r["key"]: r for r in doc["piece"]}
    CONCEPTS.mkdir(exist_ok=True)
    if args.cut:
        (key,) = args.keys
        page = cut(Image.open(args.cut), holes=rows[key].get('holes', False))
        page.save(CONCEPTS / f"{key}.png", optimize=True)
        return
    keys = [k for k in rows if not (CONCEPTS / f"{k}.png").exists()] if args.missing else args.keys
    for key in keys:
        if key not in rows:
            sys.exit(f"pieces.toml has no row `{key}`")
        started = time.time()
        img, why = ask(doc, rows[key])
        if img is None:
            sys.exit(f"{key}: {why}")
        if args.raw:
            args.raw.mkdir(parents=True, exist_ok=True)
            img.save(args.raw / f"{key}-seed{rows[key]['seed']}.png")
        page = cut(img, holes=rows[key].get('holes', False))
        if page is None:
            sys.exit(f"{key}: the picture is all ground")
        page.save(CONCEPTS / f"{key}.png", optimize=True)
        print(f"{key}: {img.size[0]}x{img.size[1]} in {time.time() - started:.0f} s -> concepts/{key}.png")


if __name__ == "__main__":
    main()
