"""The Baška tablet's hand, drawn here as strokes for the monastery's stones (docs/CONTENT.md
14.6j): this project's own drawing, no font and no traced picture.

Each letter was drawn after its form on the tablet (about 1100, public domain), read on two
photographs: a photograph of a cast on S. Kempgen's slides of 2015 (read only, never traced)
and the Hrvatska enciklopedija's photograph of the original (Wikimedia Commons, PD-Croatia and
PD-US-expired), which every form was checked against. Where the tablet has two forms of a
letter and both are cut, both are here (a round and triangular; i and the Latin-type stick I;
o and the Latin-type ring O; t and the Latin-type T; ci with a box and ci with a ring).

A glyph is (width, strokes) in units of the letter body: x from 0 to the width, y from 0 (the
top of the body) to 1 (its foot). Strokes:
  ('L', x1, y1, x2, y2)                 a line
  ('P', [(x, y), ...])                  an open polyline
  ('Q', [(x, y), ...])                  a closed polyline
  ('E', cx, cy, rx, ry, a0, a1)         an elliptic arc, degrees, 0 = +x, 90 = +y (down)
  ('D', cx, cy, r)                      a dot (filled)

`LETTER` gives each form the code point of the letter it is (the Latin-type forms are typed as
the Glagolitic letter they stand for; Unicode has no code point of their own).
"""


def circle(cx, cy, r):
    return ('E', cx, cy, r, r, 0, 360)


def rect(x0, y0, x1, y1):
    return ('Q', [(x0, y0), (x1, y0), (x1, y1), (x0, y1)])


GLYPHS = {
    # a, az: a cross whose bar droops at both ends (line 7, da)
    'a': (0.90, [('L', 0.06, 0.42, 0.84, 0.42), ('L', 0.06, 0.42, 0.06, 0.72),
                 ('L', 0.84, 0.42, 0.84, 0.60), ('L', 0.47, 0.14, 0.47, 0.90)]),
    # triangular a (line 9, opatъ): a triangle pointing right between two uprights
    'a3': (0.80, [('L', 0.06, 0.08, 0.06, 0.92), ('L', 0.74, 0.08, 0.74, 0.92),
                  ('L', 0.06, 0.08, 0.74, 0.50), ('L', 0.06, 0.92, 0.74, 0.50),
                  ('L', 0.06, 0.50, 0.74, 0.50)]),
    # b, buki (line 9, boga): three prongs on a bar, the left one running on as a tail
    'b': (0.95, [('L', 0.10, 0.22, 0.10, 0.82), ('L', 0.45, 0.18, 0.45, 0.55),
                 ('L', 0.80, 0.22, 0.80, 0.55), ('L', 0.10, 0.55, 0.80, 0.55),
                 ('P', [(0.10, 0.82), (0.55, 0.88), (0.78, 0.84), (0.92, 0.76)])]),
    # v, vidi (line 10, svoeju): two rings on stems joined below
    'v': (1.00, [circle(0.22, 0.24, 0.15), circle(0.78, 0.24, 0.15),
                 ('L', 0.27, 0.38, 0.30, 0.62), ('L', 0.73, 0.38, 0.70, 0.62),
                 ('E', 0.50, 0.62, 0.20, 0.22, 0, 180)]),
    # g, glagolje (line 7, the number 4): a hooked seven joined to a small box
    'g': (0.95, [('P', [(0.08, 0.30), (0.08, 0.08), (0.42, 0.08), (0.20, 0.88)]),
                 ('L', 0.31, 0.48, 0.55, 0.48), rect(0.55, 0.30, 0.90, 0.68)]),
    # d, dobro (line 9, Dbrovitъ): two rings joined by an arch
    'd': (1.05, [circle(0.20, 0.72, 0.17), circle(0.85, 0.70, 0.17),
                 ('P', [(0.30, 0.58), (0.30, 0.10), (0.68, 0.10), (0.72, 0.54)])]),
    # e, jest (line 10, svoeju): three bars on an upright at the right
    'e': (0.62, [('L', 0.56, 0.10, 0.56, 0.90), ('L', 0.08, 0.10, 0.56, 0.10),
                 ('L', 0.22, 0.50, 0.56, 0.50), ('L', 0.08, 0.90, 0.56, 0.90)]),
    # zh, zivite (line 8, ize): two boxes with inner ascenders
    'zh': (1.05, [rect(0.06, 0.42, 0.42, 0.88), ('L', 0.42, 0.08, 0.42, 0.42),
                  rect(0.60, 0.42, 0.98, 0.88), ('L', 0.60, 0.08, 0.60, 0.42),
                  ('L', 0.42, 0.42, 0.60, 0.42)]),
    # z, zemlja (line 9, azъ): a tall halved box joined to a small box
    'z': (0.95, [rect(0.06, 0.08, 0.36, 0.88), ('L', 0.06, 0.46, 0.36, 0.46),
                 rect(0.56, 0.42, 0.92, 0.88), ('L', 0.36, 0.46, 0.56, 0.46)]),
    # i, i (value 20) (line 8, vajlisti): a box on a bowl
    'i': (0.95, [('L', 0.04, 0.50, 0.92, 0.50), ('E', 0.48, 0.50, 0.42, 0.40, 0, 180),
                 ('P', [(0.28, 0.50), (0.28, 0.12), (0.68, 0.12), (0.68, 0.50)])]),
    # the Latin-type I, a stick (line 10, bratiju; line 9, brovitъ)
    'I': (0.30, [('L', 0.15, 0.08, 0.15, 0.92)]),
    # ize (value 10): two cups on a bar over an hourglass. The tablet's one in the number 12 is
    # worn; drawn after Zubrinic's chart of the tablet's letters (Kempgen, slide 21).
    'izh': (0.95, [('L', 0.16, 0.10, 0.16, 0.32), ('L', 0.38, 0.10, 0.38, 0.32),
                   ('L', 0.56, 0.10, 0.56, 0.32), ('L', 0.78, 0.10, 0.78, 0.32),
                   ('L', 0.06, 0.32, 0.88, 0.32),
                   ('P', [(0.18, 0.32), (0.47, 0.62), (0.76, 0.32)]),
                   ('Q', [(0.47, 0.62), (0.20, 0.92), (0.74, 0.92)])]),
    # dj, djerv (line 8, vajlisti, worn): a small n-shape and an R-shape
    'dj': (0.95, [('P', [(0.06, 0.90), (0.06, 0.42), (0.32, 0.42), (0.32, 0.90)]),
                  ('L', 0.45, 0.12, 0.45, 0.90),
                  ('P', [(0.45, 0.12), (0.82, 0.12), (0.82, 0.48), (0.45, 0.48)]),
                  ('L', 0.60, 0.48, 0.88, 0.90)]),
    # k, kako (line 7, klъni): a diagonal, a bar, a drop
    'k': (0.75, [('P', [(0.42, 0.06), (0.12, 0.46), (0.68, 0.46), (0.68, 0.92)])]),
    # l, ljudi (line 9, moli): two boxes whose ascenders meet in an arch
    'l': (1.05, [rect(0.06, 0.42, 0.40, 0.88), rect(0.62, 0.42, 0.98, 0.88),
                 ('P', [(0.40, 0.42), (0.40, 0.14), (0.47, 0.06), (0.55, 0.06),
                        (0.62, 0.14), (0.62, 0.42)])]),
    # the Latin-type M (line 8, amnъ; line 9, moli)
    'M': (0.85, [('P', [(0.08, 0.90), (0.08, 0.10), (0.42, 0.62), (0.76, 0.10), (0.76, 0.90)])]),
    # n, nas (line 8, amnъ): a P with a low crossbar
    'n': (0.75, [('L', 0.30, 0.08, 0.30, 0.92), ('L', 0.30, 0.08, 0.50, 0.08),
                 ('E', 0.50, 0.28, 0.20, 0.20, -90, 90), ('L', 0.50, 0.48, 0.30, 0.48),
                 ('L', 0.06, 0.70, 0.52, 0.70)]),
    # o, on (line 9, opatъ; line 7, toce): two stacked boxes joined at the right
    'o': (0.62, [('P', [(0.08, 0.44), (0.08, 0.08), (0.56, 0.08), (0.56, 0.92),
                        (0.08, 0.92), (0.08, 0.56), (0.56, 0.56)]),
                 ('L', 0.08, 0.44, 0.56, 0.44)]),
    # the Latin-type O (line 7, to; line 9, moli; line 9, brovitъ; line 10, svoeju)
    'O': (0.75, [('E', 0.37, 0.50, 0.30, 0.40, 0, 360)]),
    # p, pokoj (line 9, opatъ; line 7, poreče): a bar, a leg with a foot, a hanging cell
    'p': (0.95, [('P', [(0.04, 0.24), (0.04, 0.16), (0.92, 0.16)]),
                 ('P', [(0.28, 0.16), (0.28, 0.86), (0.12, 0.88)]),
                 ('P', [(0.58, 0.16), (0.58, 0.86), (0.90, 0.86), (0.90, 0.16)])]),
    # r, rci (line 7, poreče)
    'r': (0.70, [('P', [(0.62, 0.14), (0.62, 0.08), (0.10, 0.08), (0.10, 0.88),
                        (0.62, 0.88), (0.62, 0.44), (0.10, 0.44)])]),
    # s, slovo (line 10, siju): a hooked bar over an hourglass
    's': (0.90, [('P', [(0.05, 0.27), (0.04, 0.18), (0.86, 0.18), (0.85, 0.27)]),
                 ('P', [(0.16, 0.18), (0.45, 0.55), (0.74, 0.18)]),
                 ('Q', [(0.45, 0.55), (0.18, 0.90), (0.72, 0.90)])]),
    # t, tvrdo (line 8, stae; line 8, vajlisti): an overhanging bar over two cells
    't': (0.95, [('L', 0.04, 0.32, 0.92, 0.32),
                 ('P', [(0.12, 0.32), (0.12, 0.90), (0.46, 0.90), (0.46, 0.32)]),
                 ('P', [(0.52, 0.32), (0.52, 0.90), (0.86, 0.90), (0.86, 0.32)])]),
    # the Latin-type T (line 10, bratiju): much like az; its bar higher, its stem shorter
    'T': (0.85, [('L', 0.08, 0.30, 0.80, 0.30), ('L', 0.08, 0.30, 0.08, 0.52),
                 ('L', 0.80, 0.30, 0.80, 0.46), ('L', 0.42, 0.10, 0.42, 0.85)]),
    # u, uk (line 8, lucie): a halved box and a D through one bar
    'u': (0.90, [rect(0.06, 0.10, 0.38, 0.90), ('L', 0.06, 0.50, 0.86, 0.50),
                 ('E', 0.38, 0.50, 0.48, 0.40, -90, 90)]),
    # h, her (line 10, dahъ): a hook joined to a box
    'h': (0.90, [('P', [(0.36, 0.06), (0.10, 0.34), (0.48, 0.34)]), rect(0.48, 0.34, 0.88, 0.90)]),
    # ci, the form with a box (line 8, lucie)
    'c_box': (0.95, [rect(0.08, 0.08, 0.40, 0.40),
                     ('P', [(0.40, 0.40), (0.52, 0.86), (0.70, 0.58), (0.92, 0.72)])]),
    # ci, the form with a ring (line 10, crěkъvъ)
    'c_ring': (1.05, [circle(0.24, 0.30, 0.20),
                      ('P', [(0.36, 0.46), (0.48, 0.74), (0.62, 0.58), (0.78, 0.46),
                             (0.88, 0.50), (0.92, 0.66)])]),
    # crv (line 7, poreče): a box with arms out to both sides
    'ch': (1.00, [('L', 0.30, 0.08, 0.32, 0.50), ('L', 0.16, 0.50, 0.72, 0.50),
                  ('L', 0.30, 0.50, 0.12, 0.90),
                  ('P', [(0.42, 0.50), (0.42, 0.78), (0.58, 0.78), (0.58, 0.50)]),
                  ('L', 0.62, 0.50, 0.84, 0.10), ('L', 0.66, 0.50, 0.90, 0.90)]),
    # jer (line 9, opatъ): a cup and a D on one bar
    'jer': (1.00, [('P', [(0.06, 0.44), (0.06, 0.88), (0.36, 0.88), (0.36, 0.44)]),
                   ('L', 0.06, 0.44, 0.94, 0.44), ('L', 0.58, 0.08, 0.58, 0.92),
                   ('E', 0.58, 0.50, 0.36, 0.42, -90, 90)]),
    # jat (line 8, stae): a triangle with a crossbar and an upright from the apex
    'jat': (1.00, [('Q', [(0.50, 0.06), (0.04, 0.92), (0.96, 0.92)]),
                   ('L', 0.24, 0.56, 0.76, 0.56), ('L', 0.50, 0.06, 0.50, 0.56)]),
    # ju (line 10, svoeju): a bar, a slanting leg, a hanging cell
    'ju': (1.00, [('L', 0.06, 0.18, 0.94, 0.18), ('L', 0.36, 0.18, 0.12, 0.88),
                  ('P', [(0.60, 0.18), (0.60, 0.86), (0.92, 0.86), (0.92, 0.18)])]),
    # the dot that marks a number
    'dot': (0.30, [('D', 0.15, 0.50, 0.07)]),
}

# A titlo: an arched stroke over a letter, as over the t of s(ve)tae on line 8.
TITLO = ('E', 0.5, 0.02, 0.55, 0.12, 200, 340)

# The code point each form is typed as (U+00B7 for the dot).
LETTER = {
    'a': 0x2C30, 'a3': 0x2C5D, 'b': 0x2C31, 'v': 0x2C32, 'g': 0x2C33, 'd': 0x2C34, 'e': 0x2C35,
    'zh': 0x2C36, 'z': 0x2C38, 'izh': 0x2C39, 'i': 0x2C3B, 'I': 0x2C3B, 'dj': 0x2C3C, 'k': 0x2C3D,
    'l': 0x2C3E, 'M': 0x2C5E, 'n': 0x2C40, 'o': 0x2C41, 'O': 0x2C41, 'p': 0x2C42, 'r': 0x2C43,
    's': 0x2C44, 't': 0x2C45, 'T': 0x2C45, 'u': 0x2C46, 'h': 0x2C48, 'c_box': 0x2C4C,
    'c_ring': 0x2C4C, 'ch': 0x2C4D, 'jer': 0x2C4F, 'jat': 0x2C51, 'ju': 0x2C53, 'dot': 0x00B7,
}
