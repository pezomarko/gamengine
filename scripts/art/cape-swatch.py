#!/usr/bin/env python3
"""A cape's texture (EQUIPMENT.md 5.3): ours, drawn here. Cloth of one colour with a hem
of another along the bottom, 64 texels a side, the weave a seeded noise so that the file
is the same every time.

    scripts/art/cape-swatch.py OUT.png [R G B  HEM_R HEM_G HEM_B]      (0..255)

Without colours: the item's, red cloth with a gold hem. Needs Pillow.
"""
import random
import sys
from PIL import Image

c = [int(x) for x in sys.argv[2:8]] or [118, 22, 30, 176, 138, 58]
cloth, hem = tuple(c[:3]), tuple(c[3:])
shade = tuple(v // 2 for v in cloth)      # the dark line above the hem
random.seed(7)
im = Image.new("RGB", (64, 64))
px = im.load()
for y in range(64):
    for x in range(64):
        n = random.randint(-7, 7)
        base = hem if y >= 57 else shade if y >= 55 else cloth
        px[x, y] = tuple(max(0, min(255, v + n)) for v in base)
im.save(sys.argv[1])
