"""A9 (2026-12-25): the Elder's clips as baked, measured on her own posed skin with the wand and the book:

1. the anchors at every key and at the strike (TIP, BOOK, the book's normal and its far edge's way, the
   palms), against the SOLVE targets of the draft (drafts/abilities/elder/clips.toml);
2. the props' clearance from her in every frame: the least distance from her skin (the holding hand and
   the forearm by the grip left out) to the book's box and to the wand's shape, and the wand's from the
   book (negative: inside);
3. her joints: the elbows' bend, the forearms' twist, the wrists' bend and twist (a9_solve.joints);
4. the feet on the floor and the head's height.

    python3 -I a9_measure.py ROOT > a9_measure.txt
"""
import math
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import a9_fk  # noqa: E402
import a9_clash  # noqa: E402
import a9_solve  # noqa: E402

F, S, B = a9_fk.F, a9_fk.S, a9_fk.B
fmt = a9_fk.fmt
CLIPS = ['idle_focus', 'wand_zap', 'mend_lift', 'purify_wash', 'field_plant', 'field_raise', 'flick_focus', 'ward', 'ward_jolt']
# The draft's targets (A8 clips.toml): (clip, time, anchor, point)
TARGETS = [
    ('idle_focus', 0.0, 'BOOK', (3.5, 7.5, 24.5)),
    ('wand_zap', 0.1, 'BOOK', (6, 8, 27)), ('wand_zap', 0.2, 'BOOK', (8, 8, 30)), ('wand_zap', 0.3333, 'BOOK', (6, 8, 27)),
    ('wand_zap', 0.2, 'TIP', (28.5, -4.4, 41.9)),
    ('mend_lift', 0.1, 'BOOK', (7, 7, 31)), ('mend_lift', 0.2, 'BOOK', (10, 6, 37)), ('mend_lift', 0.3, 'BOOK', (10, 6, 37)),
    ('mend_lift', 0.2, 'TIP', (28.5, -4.4, 41.9)),
    ('purify_wash', 0.0667, 'BOOK', (6, 5, 31)), ('purify_wash', 0.0667, 'TIP', (8, -4, 34)),
    ('purify_wash', 0.1333, 'BOOK', (9, 3, 36)), ('purify_wash', 0.1333, 'TIP', (9, 1, 40)),
    ('purify_wash', 0.2667, 'BOOK', (6, 14, 30)), ('purify_wash', 0.2667, 'TIP', (12, -20, 26)),
    ('field_plant', 0.2, 'TIP', (2, -12, 58)), ('field_plant', 0.3333, 'TIP', (22, -9, 44)), ('field_plant', 0.4, 'TIP', (20, -8, 28)),
    ('field_raise', 0.1333, 'TIP', (10, -8, 50)), ('field_raise', 0.1333, 'BOOK', (9, 6, 36)),
    ('field_raise', 0.2667, 'TIP', (14, -6, 58)), ('field_raise', 0.2667, 'BOOK', (12, 5, 44)),
    ('field_raise', 0.4, 'TIP', (22, -5, 37)), ('field_raise', 0.4, 'BOOK', (12, 5, 44)),
    ('ward', 0.1333, 'BOOK', (12, 4, 38)), ('ward', 0.1333, 'TIP', (6, -12, 24)), ('ward', 0.6333, 'BOOK', (12, 4, 38.8)),
]


def box_distance(q, box):
    """Signed distance from a point (book space) to the book's box: + outside, - inside."""
    x0, x1, y0, y1, z0, z1 = box
    c = ((x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2)
    h = ((x1 - x0) / 2, (y1 - y0) / 2, (z1 - z0) / 2)
    d = [abs(q[i] - c[i]) - h[i] for i in range(3)]
    out = math.sqrt(sum(max(0.0, x) ** 2 for x in d))
    inside = min(max(d[0], d[1], d[2]), 0.0)
    return out + inside


def wand_distance(q, shape):
    """Signed distance (roughly) from a point (wand space) to the wand: its section's half width at that x."""
    if q[0] < shape.xmin:
        dx = shape.xmin - q[0]
    elif q[0] > shape.xmax:
        dx = q[0] - shape.xmax
    else:
        dx = 0.0
    k = int(math.floor(min(max(q[0], shape.xmin), shape.xmax - 1e-6)))
    e = shape.bins.get(min(max(k, shape.lo), shape.hi - 1))
    r = max(e[1] - e[0], e[3] - e[2]) / 2
    radial = math.hypot(q[1], q[2]) - r
    if dx > 0:
        return math.hypot(dx, max(0.0, radial))
    return radial


def clearances(body, clash, rot, off, wand=True):
    sk = body.skin(rot, off)
    sv = S.skinned(body.verts, sk)
    ar, al = F.attach_right(body.piv, sk), F.attach_left(body.piv, sk)
    grip_r, grip_l = F.m_pt(ar, (0, 0, 0)), F.m_pt(al, (0, 0, 0))
    bb, wb = a9_clash.inverse_rt(al), a9_clash.inverse_rt(ar)
    book, wnd, who_b, who_w = 1e9, 1e9, '', ''
    for i, p in sv.items():
        part = body.part[i]
        if not (part in ('hand_l', 'prop_l') or (part == 'forearm_l' and math.dist(p, grip_l) < 3.5)):
            d = box_distance(F.m_pt(bb, p), clash.box)
            if d < book:
                book, who_b = d, part
        if wand and not (part in ('hand_r', 'prop_r') or (part == 'forearm_r' and math.dist(p, grip_r) < 4.0)):
            d = wand_distance(F.m_pt(wb, p), clash.wand)
            if d < wnd:
                wnd, who_w = d, part
    wb_d = 1e9
    if wand:
        for q in clash.wand_points:
            wb_d = min(wb_d, box_distance(F.m_pt(bb, F.m_pt(ar, q)), clash.box))
    return book, who_b, wnd, who_w, wb_d


def anchors(body):
    """5. The anchors at each clip's strike (and the guard's rest), for the effects' recipes and their
    fallback (ELDER-KIT.md 0.4): where the glows and the bolt's release are drawn from."""
    print('\n# 5. The anchors at the strike (her feet frame, units; a normal and a way are unit vectors)\n')
    print('| Clip | At | TIP | BOOK | BOOK_N (cover) | BOOK_UP (to its far edge) | PALM_R | PALM_L |')
    print('|---|---|---|---|---|---|---|---|')
    for key in CLIPS:
        c = body.clip(key)
        times = [('strike', c.strike)] if c.strike is not None else []
        if c.rest is not None:
            times.append(('rest', c.rest))
        if not times:
            times = [('first frame', 0.0)]
        for name, t in times:
            p = body.points(*body.pose_at(key, t))
            print(f'| `{key}` | {name} {t:.2f} s | {fmt(p["TIP"])} | {fmt(p["BOOK"])} | {fmt(p["BOOK_N"], 5, 2)} | '
                  f'{fmt(p["BOOK_UP"], 5, 2)} | {fmt(p["PALM_R"])} | {fmt(p["PALM_L"])} |')


def main():
    root = sys.argv[1]
    body = a9_fk.Elder(root)
    clash = a9_clash.Clash(body)
    if '--anchors' in sys.argv:
        return anchors(body)
    print('# 1. The anchors against the draft\'s SOLVE targets (her feet frame, units)\n')
    for key, t, anchor, want in TARGETS:
        p = body.points(*body.pose_at(key, t))
        got = p[anchor]
        print(f'{key:12s} {t:6.4f} {anchor:4s} want {fmt(want)} got {fmt(got)}  {math.dist(got, want):4.1f} u off'
              f'  | book n {fmt(p["BOOK_N"], 5, 2)} far edge {fmt(p["BOOK_UP"], 5, 2)} | wand way {fmt(p["WAND_DIR"], 5, 2)}')
    print('\n# 2. Clearance in every frame (least distance, units; negative: inside), 3. joints, 4. feet and head\n')
    for key in CLIPS:
        c = body.clip(key)
        rows = []
        for f in range(len(c.frames)):
            rot, off = c.frames[f]
            rot = list(rot) + [(0.0, 0.0, 0.0, 1.0)] * 3
            off = tuple(x * body.hips_z for x in off)
            book, wb, wnd, ww, w_b = clearances(body, clash, rot, off, wand=key != 'flick_focus')
            jl = a9_solve.joints(rot[B['forearm_l']], rot[B['hand_l']], 'l')
            jr = a9_solve.joints(rot[B['forearm_r']], rot[B['hand_r']], 'r')
            p = body.points(rot, off)
            feet = min(p['foot_l'][2], p['foot_r'][2])
            rows.append((f, book, wb, wnd, ww, w_b, jl, jr, feet, p['head'][2], p))
        print(f'== {key}: {len(c.frames)} frames, strike {c.strike}, rest {c.rest}')
        lb = min(rows, key=lambda r: r[1])
        lw = min(rows, key=lambda r: r[3])
        lwb = min(rows, key=lambda r: r[5])
        print(f'   book from her: least {lb[1]:5.2f} u ({lb[2]}, frame {lb[0]}); wand from her: least {lw[3]:5.2f} u ({lw[4]}, frame {lw[0]}); '
              f'wand from the book: least {lwb[5]:5.2f} u (frame {lwb[0]})')
        print(f'   left elbow bend {min(r[6][1] for r in rows):4.0f}..{max(r[6][1] for r in rows):4.0f} deg, off its hinge at most '
              f'{max(r[6][0] for r in rows):3.0f}; forearm twist at most {max(abs(r[6][2]) for r in rows):3.0f}; wrist twist at most '
              f'{max(abs(r[6][3]) for r in rows):3.0f}, bend at most {max(r[6][4] for r in rows):3.0f}')
        print(f'   right elbow bend {min(r[7][1] for r in rows):4.0f}..{max(r[7][1] for r in rows):4.0f} deg, off its hinge at most '
              f'{max(r[7][0] for r in rows):3.0f}; forearm twist at most {max(abs(r[7][2]) for r in rows):3.0f}; wrist twist at most '
              f'{max(abs(r[7][3]) for r in rows):3.0f}, bend at most {max(r[7][4] for r in rows):3.0f}')
        print(f'   the lower foot {min(r[8] for r in rows):4.1f}..{max(r[8] for r in rows):4.1f} u; the head bone {min(r[9] for r in rows):4.1f}'
              f'..{max(r[9] for r in rows):4.1f} u')
        for f, book, wb, wnd, ww, w_b, jl, jr, feet, head, p in rows:
            mark = ' <- strike' if c.strike is not None and abs(f / 30 - c.strike) < 1 / 60 else ''
            mark += ' <- rest' if c.rest is not None and abs(f / 30 - c.rest) < 1 / 60 else ''
            print(f'   {f / 30:4.2f} tip {fmt(p["TIP"])} book {fmt(p["BOOK"])} n {fmt(p["BOOK_N"], 5, 2)} | clear: book {book:5.2f} '
                  f'wand {wnd:5.2f} w-b {w_b:5.2f}{mark}')


if __name__ == '__main__':
    main()
