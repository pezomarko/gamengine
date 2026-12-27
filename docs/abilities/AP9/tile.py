#!/usr/bin/env python3
"""AP9: tile crops of a burst's frames into one picture, to look at them.
   tile.py DIR TAG OUT x0,y0,x1,y1 COLS SCALE f1,f2,...   (frames by number; 0 = TAG-00-before, 99 = TAG-99-after)"""
import sys
from PIL import Image, ImageDraw
d, tag, out, box, cols, scale, frames = sys.argv[1:8]
box = tuple(int(v) for v in box.split(',')); cols = int(cols); scale = float(scale)
tiles = []
for f in frames.split(','):
    f = int(f)
    name = f'{tag}-00-before' if f == 0 else f'{tag}-99-after' if f == 99 else f'{tag}-{f:02d}'
    im = Image.open(f'{d}/{name}.png').convert('RGB').crop(box)
    ImageDraw.Draw(im).text((6, 4), name, fill=(255, 255, 0))
    tiles.append(im)
w, h = tiles[0].size
rows = (len(tiles) + cols - 1) // cols
sheet = Image.new('RGB', (w * cols, h * rows))
for i, t in enumerate(tiles):
    sheet.paste(t, ((i % cols) * w, (i // cols) * h))
sheet = sheet.resize((int(w * cols * scale), int(h * rows * scale)))
sheet.save(out)
print(out, sheet.size)
