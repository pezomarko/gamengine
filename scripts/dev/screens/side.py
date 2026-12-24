#!/usr/bin/env python3
"""A mockup beside the picture of its screen (scripts/dev/screens-run.sh).

    side.py MAP MOCKUPS OUT WxH

Reads MAP (`MOCKUP | SHOT, SHOT`), takes MOCKUPS/MOCKUP.png (for a frame 720 lines high
the `-720p` proof where the plan has one) and OUT/WxH/SHOT.png, and writes
OUT/side/MOCKUP-WxH.jpg (the mockup left, the pictures right, all at the frame's height)
and OUT/side-WxH.jpg, every pair under the other at a third of the size. Prints `shot PATH`
for every picture it used (the contrast probe's list), a line for every mockup that has
no picture yet, and ends in an error if there is one. Needs Pillow.
"""
import os
import sys

from PIL import Image, ImageDraw

conf, mockups, out, size = sys.argv[1:5]
w, h = (int(v) for v in size.split("x"))
pairs, missing = [], []
for line in open(conf, encoding="utf-8"):
    line = line.split("#")[0].strip()
    if not line:
        continue
    mock, _, shots = (p.strip() for p in line.partition("|"))
    shots = [s.strip() for s in shots.split(",") if s.strip()]
    found = [os.path.join(out, size, s + ".png") for s in shots]
    found = [p for p in found if os.path.exists(p)]
    if not found:
        why = "no shot named in the map" if not shots else "its shot was not taken: " + ", ".join(shots)
        missing.append(f"not shown yet: {mock} ({why})")
        continue
    pairs.append((mock, found))

os.makedirs(os.path.join(out, "side"), exist_ok=True)
rows = []
for mock, found in pairs:
    proof = os.path.join(mockups, f"{mock}-720p.png")
    plain = os.path.join(mockups, f"{mock}.png")
    src = proof if h <= 720 and os.path.exists(proof) else plain
    if not os.path.exists(src):
        missing.append(f"no mockup {plain}")
        continue
    pics = [Image.open(src).convert("RGB")] + [Image.open(p).convert("RGB") for p in found]
    # All at the frame's height: a mockup is 1920x1080 (or its 1280x720 proof).
    pics = [p if p.height == h else p.resize((round(p.width * h / p.height), h), Image.LANCZOS) for p in pics]
    gap = 8
    side = Image.new("RGB", (sum(p.width for p in pics) + gap * (len(pics) - 1), h), (20, 16, 14))
    x = 0
    for p in pics:
        side.paste(p, (x, 0))
        x += p.width + gap
    side.save(os.path.join(out, "side", f"{mock}-{size}.jpg"), quality=88)
    rows.append((mock, side))
    for p in found:
        print("shot", p)

if rows:
    # The sheet: every pair at a third, its name over it.
    third = [(m, s.resize((s.width // 3, s.height // 3), Image.LANCZOS)) for m, s in rows]
    label = 14
    sheet = Image.new("RGB", (max(s.width for _, s in third), sum(s.height + label + 6 for _, s in third)), (20, 16, 14))
    draw, y = ImageDraw.Draw(sheet), 0
    for m, s in third:
        draw.text((2, y + 1), f"{m}: the mockup, then the game at {size}", fill=(232, 228, 214))
        sheet.paste(s, (0, y + label))
        y += s.height + label + 6
    sheet.save(os.path.join(out, f"side-{size}.jpg"), quality=85)

total = len(pairs) + len([m for m in missing if m.startswith("not shown")])
print(f"screens at {size}: {len(rows)} of {total} mockups have a picture beside them (in {out}/side)")
for m in missing:
    print(m)
sys.exit(1 if missing else 0)
