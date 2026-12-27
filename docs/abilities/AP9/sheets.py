#!/usr/bin/env python3
"""AP9: a contact sheet for each of her abilities, per style, from the stage's bursts: the
tester's "before" frames of the same ability first (T2, main 01c8fb99), then the frame before
the press, frames spread over the ability's span by their time after the press (from the
burst's frames.tsv), and the frame after. Thumbnails a third of 1920x1080; the frames
themselves stay in RAW.   sheets.py"""
import csv, os
from PIL import Image, ImageDraw, ImageFont
C = 'gamengine-teams/captures'
T2 = f'{C}/sorceress-before'
OUT = f'{C}/AP9'
W, H, COLS, PAD, LAB = 640, 360, 4, 6, 34
try:
    FONT = ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf', 20)
except OSError:
    FONT = ImageFont.load_default()
# style, tag, title, span in seconds, the tester's frames
KIT = [
    ('action', 'a-fbolt', 'Firebolt', 0.75, ['a-fbolt-02', 'a-fbolt-03', 'a-fbolt-05']),
    ('action', 'a-burst', 'Flame Burst', 0.75, ['a-burst-02', 'a-burst-04', 'a-burst-06']),
    ('action', 'a-fball', 'Fireball', 1.20, ['a-fball-04', 'a-fball-07', 'a-fball-10']),
    ('action', 'a-seal', 'Seal of Silence', 0.90, ['a-seal-05', 'a-seal-10', 'a-seal-12']),
    ('action', 'a-parry', 'Parry (a whiff)', 0.75, ['a-parry-03', 'a-parry-05']),
    ('action', 'a-quick', 'Quickening', 0.60, ['a-quick-03', 'a-quick-06']),
    ('action', 'a-flick', 'Ember Flick', 0.55, ['a-flick-01', 'a-flick-02', 'a-flick-03']),
    ('fps', 'f-fbolt', 'Firebolt', 0.75, ['f-fbolt-02', 'f-fbolt-03', 'f-fbolt-05']),
    ('fps', 'f-fball', 'Fireball', 1.20, ['f-fball-04', 'f-fball-07', 'f-fball-10']),
    ('fps', 'f-seal', 'Seal of Silence', 0.90, ['f-seal-05', 'f-seal-11', 'f-seal-13']),
    ('fps', 'f-quick', 'Quickening', 0.60, ['f-quick-03']),
    ('fps', 'f-flick', 'Ember Flick', 0.55, ['f-flick-01', 'f-flick-03']),
]
N = 11
KIT.append(('action', 'a-met-6', 'Parry (met: the sixth press of the sweep)', 0.55, ['../action-sweep/as2-p05c', '../action-sweep/as2-p05d']))
for style, tag, title, span, before in KIT:
    raw = f'{OUT}/{style}/' + ('met' if 'met' in tag else 'raw')
    rows = list(csv.DictReader(open(f'{raw}/{tag}.frames.tsv'), delimiter='\t'))
    t0 = float(rows[0]['run_s'])
    times = [(r['picture'], float(r['run_s']) - t0) for r in rows]
    picks = []
    for k in range(N):
        want = span * k / (N - 1)
        name, t = min(times, key=lambda p: abs(p[1] - want))
        if not picks or picks[-1][0] != name:
            picks.append((name, t))
    tiles = [(f'{T2}/{style}/{b}.png', f'BEFORE (T2): {b}') for b in before]
    if os.path.exists(f'{raw}/{tag}-00-before.png'):
        tiles.append((f'{raw}/{tag}-00-before.png', f'{tag}-00-before'))
    tiles += [(f'{raw}/{n}.png', f'{n}  {t * 1000:.0f} ms') for n, t in picks]
    if os.path.exists(f'{raw}/{tag}-99-after.png'):
        tiles.append((f'{raw}/{tag}-99-after.png', f'{tag}-99-after'))
    rows_n = (len(tiles) + COLS - 1) // COLS
    sheet = Image.new('RGB', (COLS * (W + PAD) + PAD, rows_n * (H + LAB + PAD) + PAD + 44), (24, 24, 24))
    d = ImageDraw.Draw(sheet)
    d.text((PAD, 8), f'{title}, {"Action" if style == "action" else "First Person"}: the stage, slot 32, 1920x1080 frames at a third', fill=(255, 255, 255), font=FONT)
    for i, (path, label) in enumerate(tiles):
        x = PAD + (i % COLS) * (W + PAD); y = 44 + PAD + (i // COLS) * (H + LAB + PAD)
        if os.path.exists(path):
            sheet.paste(Image.open(path).convert('RGB').resize((W, H), Image.LANCZOS), (x, y))
        d.text((x + 4, y + H + 4), label, fill=(255, 220, 120) if label.startswith('BEFORE') else (220, 220, 220), font=FONT)
    os.makedirs(f'{OUT}/sheets', exist_ok=True)
    out = f'{OUT}/sheets/{style}-{tag[2:]}.png'
    sheet.save(out)
    print(out, sheet.size, [f'{n[-2:]}@{t*1000:.0f}' for n, t in picks])
