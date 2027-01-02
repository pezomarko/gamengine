"""The marks of the pipe: a blue tip, and a butt of yellow (or blue as well).

No fixed threshold decides. What differs from the empty room is searched for blots that are bluer
(yellower) than the room's own white, by share of their own light: a mark in his shadow is darker,
not less blue. Each picture gives several candidates; which of them are the pipe is decided over
the whole movement at once: the pair of the pipe's length, held in his hands, that does not jump.
A mark that no candidate serves is left out here and filled between its neighbours by `fit`.
"""
from concurrent.futures import ProcessPoolExecutor
from multiprocessing import get_context
import os

import cv2
import numpy as np

BLUE, YELLOW = 0, 1
MOST = 6  # candidates kept of a colour in a picture
LEAST = (0.05, 0.045)  # how much bluer, yellower than the room there a blot is to be a candidate
MISS = 1.6  # what a picture without the mark costs: more than a poor candidate
JUMP = 0.35  # the pipe's lengths a mark goes in one picture (1/120 s) in the fastest cut
GAP = 40  # pictures a mark may be hidden for at a stretch


def white_of(room):
    """The room's own white (blue, green, red): what its light makes of a plain wall."""
    px = room.reshape(-1, 3)[::17].astype(np.float32)
    light = px.sum(1)
    white = np.median(px[light >= np.percentile(light, 60)], axis=0)
    return white / white.mean()


def colours(img, white):
    """How blue and how yellow each pixel is, as shares of its own light."""
    b, g, r = cv2.split(img.astype(np.float32) / white.astype(np.float32))
    light = np.maximum(np.maximum(b, g), r) + 16
    blue = (b - np.maximum(g, r)) / light
    yellow = (np.minimum(g, r) - b - 1.5 * np.maximum(r - g, 0)) / light  # skin is redder
    return blue, yellow


def _blots(share, least, corner, px, again=True):
    """`px`: the least and the most pixels of a mark. A larger blot (dark clothes are a little blue
    too) is searched once more for what is bluest in it: the tip may be before him."""
    mask = (share > least).astype(np.uint8)
    mask = cv2.morphologyEx(mask, cv2.MORPH_OPEN, np.ones((3, 3), np.uint8))
    n, lab, stats, cent = cv2.connectedComponentsWithStats(mask)
    out = []
    for j in range(1, n):
        x, y, w, h, area = stats[j]
        if area < px[0]:
            continue
        piece = share[y : y + h, x : x + w]
        own = lab[y : y + h, x : x + w] == j
        if area <= px[1]:
            at = (cent[j][0] + corner[0], cent[j][1] + corner[1])
            out.append((*at, int(area), float(piece[own].mean())))
        elif again:
            more = max(1.5 * least, 0.5 * float(np.percentile(piece[own], 99.5)))
            inner = np.where(own, piece, 0)
            out += _blots(inner, more, (corner[0] + x, corner[1] + y), px, again=False)
    return sorted(out, key=lambda c: -_strong(c))[:MOST]


def _strong(c):
    return c[3] * c[2] ** 0.25


def candidates(img, room, white, middle, reach):
    """The blue and the yellow blots by the hand (`middle`): (x, y, area, share). The tip is
    looked for within `reach` pixels, the butt within less than half of it: he holds it there."""
    out = []
    h, w = img.shape[:2]
    for k, far in enumerate((reach, 0.45 * reach)):
        x0, y0 = (int(max(0, c - far)) for c in middle)
        x1, y1 = int(min(w, middle[0] + far)), int(min(h, middle[1] + far))
        if x1 - x0 < 8 or y1 - y0 < 8:
            out.append([])
            continue
        now, bare = (cv2.GaussianBlur(p[y0:y1, x0:x1], (3, 3), 0) for p in (img, room))
        share = colours(now, white)[k] - np.maximum(colours(bare, white)[k], 0)
        out.append(_blots(share, LEAST[k], (x0, y0), (max(8, (reach / 60) ** 2), (reach / 8) ** 2)))
    return tuple(out)


def _some(job):
    files, room, white, middles, reach = job
    cv2.setNumThreads(1)
    return [candidates(cv2.imread(f), room, white, m, reach) for f, m in zip(files, middles)]


def read(files, room, middles, reach, workers=0):
    white = white_of(room)
    workers = workers or min(8, max(1, (os.cpu_count() or 2) // 2), max(1, len(files) // 8))
    parts = np.array_split(np.arange(len(files)), workers)
    jobs = [([files[i] for i in p], room, white, [middles[i] for i in p], reach) for p in parts]
    if workers == 1:
        return _some(jobs[0])
    with ProcessPoolExecutor(workers, get_context("spawn")) as pool:
        return [c for part in pool.map(_some, jobs) for c in part]


def _far(a, b):
    return np.hypot(a[0] - b[0], a[1] - b[1])


def _way(ways, long):
    """The cheapest way through the pictures' candidates (x, y, cost): one or none a picture.
    A mark that comes back after a gap is near where it went, so a wrong blot that shows for a
    moment costs more than the gap it would fill."""
    best, came = [], []
    for i, nodes in enumerate(ways):
        cost, back = [], []
        for x, y, own in nodes:
            low, whence = i * MISS, None
            for j in range(max(0, i - GAP), i):
                for k, (px, py, _) in enumerate(ways[j]):
                    gap = i - j
                    step = 1.5 * (np.hypot(x - px, y - py) / long / JUMP) ** 2 / gap
                    c = best[j][k] + (gap - 1) * MISS + step
                    if c < low:
                        low, whence = c, (j, k)
            cost.append(low + own)
            back.append(whence)
        best.append(cost)
        came.append(back)
    out = np.full((len(ways), 2), np.nan)
    ends = [(c + (len(ways) - 1 - i) * MISS, i, k) for i, cs in enumerate(best) for k, c in enumerate(cs)]
    at = min(ends)[1:] if ends else None
    while at:
        i, k = at
        out[i] = ways[i][k][:2]
        at = came[i][k]
    return out


def follow(found, hands, long, butt_is=YELLOW):
    """The tip and the butt in every picture, (n, 2) each, NaN where none is. `long`: the pipe's
    greatest length in the picture. The tip is a pipe's length from the hand at most, the butt
    less than half of it, and on the hand's other side."""
    tips, butts = [], []
    for colours_of, hand in zip(found, hands):
        blue, own = colours_of[BLUE], colours_of[butt_is]
        best = [max((c[3] for c in part), default=1) for part in (blue, own)]
        dull = lambda c, k: 0.8 * (1 - c[3] / best[k])
        across = lambda t, b: np.dot(np.subtract(t[:2], hand), np.subtract(b[:2], hand)) / long**2
        pair = lambda t, b: 0.8 * max(0, _far(t, b) / long - 1.05) * 10 + max(0, across(t, b)) * 10
        near = [b for b in own if _far(b, hand) < 0.5 * long]
        tips.append([])
        for t in blue:
            far = _far(t, hand) / long
            if 0.1 < far < 1.1:
                other = min([pair(t, b) for b in near if b is not t] + [0.8])
                # (With a blue butt too, what is close to the hand is likelier that.)
                close = 2 * max(0, 0.4 - far) if butt_is == BLUE else 0
                tips[-1].append((t[0], t[1], dull(t, 0) + other + 10 * max(0, far - 1) + close))
        butts.append([])
        for b in near:
            other = min([pair(t, b) for t in blue if t is not b and _far(t, hand) < 1.1 * long] + [0.8])
            butts[-1].append((b[0], b[1], dull(b, 1) + other))
    return _way(tips, long), _way(butts, long)


def length_of(found, hands, reach):
    """(the pipe's length in the picture, the colour of its butt), from pictures in which he
    stands still: the likeliest distance of a blue blot from a yellow one by the hand; where there
    is no yellow one in most of them, from a blue one on the hand's other side. None: no pipe."""
    for butt_is in (YELLOW, BLUE):
        seen = []
        for both, hand in zip(found, hands):
            pairs = []
            for b in both[butt_is]:
                for t in both[BLUE]:
                    apart, own, far = _far(t, b), _far(b, hand), _far(t, hand)
                    # (Two of one colour: the hand is between them, nearer to the butt.)
                    between = own < 0.6 * far and own + far < 1.15 * apart
                    if apart > 0.15 * reach and own < 0.5 * reach and (butt_is == YELLOW or between):
                        pairs.append((_strong(t) + _strong(b), apart))
            if pairs:
                seen.append(max(pairs)[1])
        if len(seen) > 0.5 * len(found):
            return float(np.median(seen)), butt_is
    return None
