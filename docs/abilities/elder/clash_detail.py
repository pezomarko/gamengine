"""A8: which of her vertices lie inside the book's box, by bone, and how deep (the least distance
to a face of the box), at chosen moments of clips. python3 -I clash_detail.py ROOT KEY:T [KEY:T ...]"""
import os
import sys
sys.dont_write_bytecode = True   # leave no cache in the other seats' folders
from collections import Counter
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import elder_fk as E  # noqa: E402
F, S = E.F, E.S


def main():
    body = E.Elder(sys.argv[1])
    (x0, x1), (y0, y1), (z0, z1) = body.book_box
    for arg in sys.argv[2:]:
        key, t = arg.split(':')
        p = body.points(*body.pose_at(key, float(t)))
        inv = E.invert(p['al'])
        pts = S.skinned(body.verts, p['skin'])
        bones, depth = Counter(), Counter()
        for i, q in pts.items():
            j = S.heaviest(body.verts[i][1], body.verts[i][2])
            b = F.m_pt(inv, q)
            if x0 <= b[0] <= x1 and y0 <= b[1] <= y1 and z0 <= b[2] <= z1:
                d = min(b[0] - x0, x1 - b[0], b[1] - y0, y1 - b[1], b[2] - z0, z1 - b[2])
                n = j
                bones[n] += 1
                depth[n] = max(depth[n], d)
        print(f'{key} {t}: book centre {E.fmt(p["BOOK"])} its +Y (out from the hand) {E.fmt(p["BOOK_Y"], 5, 2)} '
              f'face {E.fmt(p["BOOK_Z"], 5, 2)} palm_l {E.fmt(p["PALM_L"])}')
        for n, c in bones.most_common():
            print(f'    {n:12s} {c:4d} vertices, deepest {depth[n]:.2f} u')


main()
