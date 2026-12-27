"""A8 (2026-12-25): can her arms reach every SOLVE target of clips.toml? Her shoulders (upper_arm pivots) at
(-1.7, +-4.7, 42.0) in the rest pose, 16.5 u from each to the hand's prop pivot (fk_overview.txt); the book's
centre 2.9 u out of the left hand along the prop's +Y, the wand's tip 11.2 u out of the right along its +X. A
target is in reach when its distance from the shoulder is at most the arm plus the prop's offset (a straight arm
with the prop in line), and comfortable at 90 % of it. The chest's lean, where a key sets one, moves the shoulder
forward by sin(lean) x 14.4 u (the shoulder 14.4 u over the spine's pivot). Read only.

    python3 -I reach_check.py clips.toml > reach_check.txt
"""
import math
import re
import sys
import tomllib

ARM = 16.5
SHOULDER = {'l': (-1.7, 4.7, 42.0), 'r': (-1.7, -4.7, 42.0)}
OFF = {'BOOK': (2.9, 'l'), 'TIP': (11.2, 'r')}


def main():
    clips = tomllib.load(open(sys.argv[1], 'rb'))['clip']
    bad = 0
    for c in clips:
        for key in c.get('pose', []):
            lean = 0.0
            for bone in ('chest', 'spine'):
                m = re.search(r'ry\((-?[\d.]+)\)', str(key.get(bone, '')))
                if m:
                    lean += float(m.group(1))
            for bone, v in key.items():
                if not isinstance(v, str):
                    continue
                for anchor, x, y, z in re.findall(r'(BOOK|TIP) \((-?[\d.]+), (-?[\d.]+), (-?[\d.]+)\)', v):
                    off, side = OFF[anchor]
                    sh = SHOULDER[side]
                    sh = (sh[0] + math.sin(math.radians(lean)) * 14.4, sh[1], sh[2])
                    d = math.dist(sh, (float(x), float(y), float(z)))
                    most = ARM + off
                    verdict = 'out of reach' if d > most else ('at full stretch' if d > 0.9 * most else 'in reach')
                    if d > most:
                        bad += 1
                    print(f'{c["key"]:12s} {key["at"]:6.4f} {anchor:4s} ({x}, {y}, {z}): {d:5.1f} u from the {side} shoulder '
                          f'(lean {lean:+.0f} deg), at most {most:.1f}: {verdict}')
    print(f'\n{bad} target(s) out of reach')


main()
