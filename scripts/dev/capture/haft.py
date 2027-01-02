"""Where the pipe points, in space: from its two marks, the fist, and its length.

A mark is on its line of sight and the pipe is as long as it is, so a frame leaves two answers
(towards the camera or away from it), and `marks` finds several blots a colour, of his shirt too.
Neither can be told from one frame. So all directions are weighed against all blots in every frame
and the cheapest way through the whole movement is taken: a pipe turns, it does not jump.
"""
import numpy as np

GRID = 1000  # directions weighed: about six degrees apart (the solver after it is finer)
MISS = 0.05  # metres a mark is off that is nothing unusual (the fist is not found finer)
LOST = 0.15  # and how much more where the fist is hidden
HIDDEN, OPEN = 4.0, 9.0  # what a frame without the mark costs: behind him it may be, before him not
THROUGH = 4.0  # and a pipe through him
# Metres from the middle of his trunk to its side and to its front, and his head's half.
WIDE, DEEP, HEAD = 0.16, 0.16, 0.11
DULL = 6.0  # and one much paler than it is while he stands
TURNS = 0.10  # radians in a frame of 1/120 s that is nothing unusual in a cut
KNUCKLES = 0.02  # how much his knuckles' line says against the marks: it only breaks a tie


def sphere(n=GRID):
    """Directions spread evenly."""
    k = np.arange(n) + 0.5
    z, turn = 1 - 2 * k / n, k * np.pi * (1 + 5**0.5)
    r = np.sqrt(1 - z * z)
    return np.stack([r * np.cos(turn), r * np.sin(turn), z], axis=1)


def measure(tip, butt, fist, cam, stood):
    """(its length in metres, the fist's share of it from the butt). In the picture it is
    never longer than it is; the longest it is seen, at the fist's distance."""
    _, deep = cam.seen(fist)
    at, _ = cam.seen(fist)
    d = tip - butt
    apart = np.hypot(*d.T)
    # (Only where the fist is on the line between the two marks: a wrong blot is not.)
    along = np.einsum("ij,ij->i", at - butt, d) / np.maximum(apart, 1) ** 2
    beside = np.abs(np.cross(np.c_[d, 0 * apart], np.c_[at - butt, 0 * apart])[:, 2]) / np.maximum(apart, 1)
    good = np.isfinite(apart) & (beside < 0.12 * apart) & (along > 0.02) & (along < 0.6)
    long = apart * deep / cam.focal
    if (good & stood).sum() < 5:
        return None
    share = float(np.median(along[good & stood]))
    return float(max(np.median(long[good & stood]), np.percentile(long[good], 90))), share


def _miss(blots, ends, fist, loose, cam, usual):
    """(n, directions): what it costs that the mark is not where a direction has it, and which of
    the picture's blots it would be (-1: none). `ends`: (n, directions, 3); `loose`: see `directions`."""
    n, m = ends.shape[:2]
    at, deep = cam.seen(ends)
    before = cam.seen(fist)[1][:, None] - deep  # metres nearer than the fist
    cost, which = HIDDEN + (OPEN - HIDDEN) * np.clip(before / 0.15, 0, 1), np.full((n, m), -1)
    for i, some in enumerate(blots):
        for k, (x, y, _, strong) in enumerate(some):
            off = np.hypot(at[i, :, 0] - x, at[i, :, 1] - y) * deep[i] / cam.focal
            c = (off / loose[i]) ** 2 + DULL * max(0, 1 - strong / usual)
            nearer = c < cost[i]
            cost[i][nearer], which[i][nearer] = c[nearer], k
    return cost, which


def _through(fist, way, long, spine, side):
    """(n, directions): how much a pipe of that direction would go through him, or behind his
    back: it does not, and that tells before him from behind him. `spine`: (n, 3, 3), the middle
    of the hips, of the shoulders, and of the head; `side`: (n, 3), to his left."""
    out = np.zeros((len(fist), len(way)))
    hips, up = spine[:, 0], spine[:, 1] - spine[:, 0]
    neck, head = spine[:, 1], spine[:, 2] - spine[:, 1]
    ahead = np.cross(side, up)
    ahead, side = (v / np.linalg.norm(v, axis=1)[:, None] for v in (ahead, side))
    dot = lambda d, u: np.einsum("nmk,nk->nm", d, u)
    for far in np.linspace(0.25, 1.0, 6) * long:
        at = fist[:, None] + far * way[None]
        d = at - hips[:, None]
        high = dot(d, up) / np.sum(up * up, 1)[:, None]
        by = np.clip((WIDE - np.abs(dot(d, side))) / 0.06, 0, 1) * ((high > -0.1) & (high < 1.05))
        out = np.maximum(out, by * np.clip(1 - dot(d, ahead) / DEEP, 0, 2))
        d = at - neck[:, None]
        t = np.clip(dot(d, head) / np.sum(head * head, 1)[:, None], 0, 1)
        out = np.maximum(out, 1 - np.linalg.norm(d - t[..., None] * head[:, None], axis=2) / HEAD)
    return out


def directions(found, colours, usual, fist, sure, knuckles, spine, side, cam, long, share, fps):
    """The pipe's direction from butt to tip in the room, (n, 3), and the two marks (n, 2, 2) in
    pixels that go with it, NaN where none does. `found`: a frame's blots of `marks.read`;
    `colours`: the tip's and the butt's; `usual`: how strong each is while he stands;
    `sure`: how well the fist is seen (a hidden one is where it is guessed to be, give or take a hand);
    `knuckles`: from the last finger's to the first's, any length; `spine`, `side`: see `_through`."""
    way = sphere()
    n = len(fist)
    loose = MISS + LOST * (1 - np.clip(sure / 0.8, 0, 1))
    cost, which = np.zeros((n, len(way))), []
    for colour, strong, far in zip(colours, usual, (1 - share, -share)):
        ends = fist[:, None] + way[None] * far * long
        c, k = _miss([f[colour] for f in found], ends, fist, loose, cam, strong)
        cost += c
        which.append(k)
    cost += THROUGH * _through(fist, way, (1 - share) * long, spine, side)
    u = knuckles / np.maximum(np.linalg.norm(knuckles, axis=1), 1e-6)[:, None]
    cost += KNUCKLES * (1 - u @ way.T)
    turn = np.arccos(np.clip(way @ way.T, -1, 1)) * fps / 120 / TURNS
    step = np.float32(np.minimum(turn**2, 60.0) * 0.5)
    best, back = cost[0], np.zeros((n, len(way)), np.int32)
    for i in range(1, n):
        ways = best + step  # (the same from here to there as back)
        back[i] = ways.argmin(1)
        best = ways[np.arange(len(way)), back[i]] + cost[i]
    at = np.zeros(n, int)
    at[-1] = best.argmin()
    for i in range(n - 1, 0, -1):
        at[i - 1] = back[i, at[i]]
    px = np.full((n, 2, 2), np.nan)
    for e, (k, colour) in enumerate(zip(which, colours)):
        for i in range(n):
            if k[i, at[i]] >= 0:
                px[i, e] = found[i][colour][k[i, at[i]]][:2]
    return way[at], px
