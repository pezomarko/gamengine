#!/usr/bin/env python3
"""The title face (LOOK.md 2.3): MedievalSharp with a small `w` that reads.

MedievalSharp's small `w` is the uncial one, a `u` with a second bowl: "Town" reads as
"Toun", "Bow" as "Bou", "Show me the way" as "Shou me the uay" (looked at on 2026-12-23 at
the Title and Display sizes). Its capital `W` is two `V`s crossed, and its small `v` is a
plain one, so this script gives the small `w` the capital's construction: two small `v`s,
the second laid over the first so that their inner strokes cross. Nothing else is touched;
the accented `w`s are composites of `w` and follow.

The licence (SIL OFL 1.1) lets a changed font be given on under the same licence and under
another name ("MedievalSharp" is a reserved font name): this one is "Gamengine Title".

    scripts/dev/title-face.py [assets/content/ui/medievalsharp.ttf] [assets/content/ui/gm_title.ttf]

Needs fontTools (`pip install fonttools`). The output is committed; the same input gives
the same bytes.
"""
import sys

from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont

SRC = sys.argv[1] if len(sys.argv) > 1 else "assets/content/ui/medievalsharp.ttf"
OUT = sys.argv[2] if len(sys.argv) > 2 else "assets/content/ui/gm_title.ttf"
NAME = "Gamengine Title"
# How far right of the first `v` the second stands, as a share of the `v`'s ink width: the
# capital's own share (its two `V`s cross a little under half way up).
SHIFT = 0.62

font = TTFont(SRC, recalcTimestamp=False)
glyphs = font.getGlyphSet()
cmap = font.getBestCmap()
v, w = cmap[ord("v")], cmap[ord("w")]
glyf = font["glyf"]
x_min, x_max = glyf[v].xMin, glyf[v].xMax
shift = round((x_max - x_min) * SHIFT)

rec = DecomposingRecordingPen(glyphs)
glyphs[v].draw(rec)
pen = TTGlyphPen(None)
rec.replay(pen)
rec.replay(TransformPen(pen, (1, 0, 0, 1, shift, 0)))
glyf[w] = pen.glyph()
advance, bearing = font["hmtx"][v]
font["hmtx"][w] = (advance + shift, bearing)

# The reserved name goes; where the outlines come from stays written in the file.
for record in font["name"].names:
    if record.nameID in (1, 4, 16):
        record.string = NAME
    elif record.nameID == 6:
        record.string = NAME.replace(" ", "")
    elif record.nameID == 3:
        record.string = NAME + ": MedievalSharp with a small w of two small v"
font["head"].modified = font["head"].created
font.save(OUT)
print(f"title face: {OUT}: the small w is two of {v!r}, {shift} units apart, advance {advance + shift}")
