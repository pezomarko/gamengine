#!/usr/bin/env python3
"""The cape's texture (EQUIPMENT.md 5.3): ours, drawn here. Red cloth with a gold hem, 64
texels a side, the weave a seeded noise so that the file is the same every time.

    scripts/art/cape-swatch.py OUT.png

Needs Pillow. (Until 2026-12 a few lines inside scripts/dev/places-pipeline.sh.)
"""
import random
import sys
from PIL import Image

random.seed(7)
im = Image.new("RGB", (64, 64))
px = im.load()
for y in range(64):
    for x in range(64):
        n = random.randint(-7, 7)
        c = (176, 138, 58) if y >= 57 else (60, 12, 16) if y >= 55 else (118, 22, 30)
        px[x, y] = tuple(v + n for v in c)
im.save(sys.argv[1])
