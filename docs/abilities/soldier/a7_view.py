"""A7 (2026-12-24): a grid of chosen shots, cropped round him and scaled, labelled: for looking at
many moments at once on a screen (the delivered contact sheets are a7_sheets.py's, at native
pixels).

    python3 -I a7_view.py SHOTDIR OUT.png COLUMNS SCALE NAME[=LABEL] ...   (NAME may end in *)
"""
import fnmatch
import json
import os
import sys

from PIL import Image, ImageDraw, ImageFont

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import a7_sheets  # noqa: E402


def main():
    d, out, cols, scale = sys.argv[1], sys.argv[2], int(sys.argv[3]), float(sys.argv[4])
    shots = {}
    for f in sorted(os.listdir(d)):
        if f.startswith('shots-') and f.endswith('.json'):
            for s in json.load(open(os.path.join(d, f))):
                shots[os.path.basename(s['png'])[:-4]] = s
    want = []
    for a in sys.argv[5:]:
        name, _, label = a.partition('=')
        hits = sorted(n for n in shots if fnmatch.fnmatch(n, name)) if '*' in name else [name]
        want += [(h, label or None) for h in hits]
    font = ImageFont.truetype(a7_sheets.FONT, 15)
    tiles = []
    for name, label in want:
        s = shots[name]
        im = Image.open(s['png']).convert('RGB')
        x0, y0, x1, y1 = a7_sheets.box(s, 50.0, -4.0, 84.0)
        c = im.crop((x0, y0, x1, y1))
        c = c.resize((max(1, int(c.width * scale)), max(1, int(c.height * scale))), Image.LANCZOS)
        text = label or f'{name.split("-", 1)[1]} {s.get("label", "")} {s.get("stance", "")} {s.get("tau", 0) * 1000:.0f}ms'
        tiles.append((c, text, s.get('strike')))
    w = max(t[0].width for t in tiles)
    h = max(t[0].height for t in tiles) + 20
    rows = (len(tiles) + cols - 1) // cols
    sheet = Image.new('RGB', (cols * (w + 4), rows * h), (24, 24, 28))
    dr = ImageDraw.Draw(sheet)
    for i, (c, text, strike) in enumerate(tiles):
        x, y = (i % cols) * (w + 4), (i // cols) * h
        sheet.paste(c, (x, y + 20))
        dr.text((x + 2, y + 2), text[:60], fill=(255, 90, 90) if strike else (225, 225, 225), font=font)
    sheet.save(out)
    print(out, sheet.size)


if __name__ == '__main__':
    main()
