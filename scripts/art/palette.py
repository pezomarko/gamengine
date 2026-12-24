#!/usr/bin/env python3
"""The plates' palette (CONTENT.md 7): the flat colours of a person's helm and shoulder
plates, which blender-body.py lists in palette.json, as a 64 texel picture of sixteen
cells, four a row, a colour a cell. gltf-atlas.py lays it into the person's atlas.

    scripts/art/palette.py palette.json OUT.png

Needs Pillow.
"""
import json
import sys
from PIL import Image

colours = json.load(open(sys.argv[1]))
im = Image.new('RGB', (64, 64), (128, 128, 128))
px = im.load()
for i, c in enumerate(colours[:16]):
    rgb = tuple(max(0, min(255, int(round(x * 255)))) for x in c)
    for y in range((i // 4) * 16, (i // 4) * 16 + 16):
        for x in range((i % 4) * 16, (i % 4) * 16 + 16):
            px[x, y] = rgb
im.save(sys.argv[2])
