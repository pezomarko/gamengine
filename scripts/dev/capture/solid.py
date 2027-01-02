"""From points in one picture to a body in space: the 33 points a frame of `body` cleaned.

One camera sees where a point is in the picture well and how far away it is badly; the body
model's own depth lets an arm be 5 to 31 cm long in one swing. So the whole movement is solved at
once for the body that fits everything that is known of it, by least squares (Gauss and Newton,
each step exact: a frame hangs on its two neighbours, so the matrix is a band):

  the picture     a point lies on its line of sight, as far as it was seen (`sure`);
  the bones       a bone has one length in the whole film, and the left one the right one's;
  the model       its depth only chooses, softly, on which side of the picture's plane a bone lies;
  the floor       a heel or a toe that stands is on the floor and does not move;
  time            no point changes its way suddenly. This is the smoothing: it looks both ways in
                  time, so it has no lag, and it is what carries a limb that is not seen.

The room's axes, metres: x to the picture's right, y away from the camera, z up; the camera at
nothing. How far the camera looks down is read from him while he stands: he stands upright.
"""
from dataclasses import dataclass

import numpy as np

import haft
from cut import Refused

FOCAL = 0.70  # a phone's main lens filming upright: its focal length in pictures' heights
# The points kept, by MediaPipe's numbers, and the pipe's two ends after them.
KEPT = (0, 7, 8, *range(11, 21), *range(23, 33))
AT = {k: i for i, k in enumerate(KEPT)}
TIP, BUTT = len(KEPT), len(KEPT) + 1
POINTS = len(KEPT) + 2
# Bones by the left point's numbers (the right one's are one more), and their name.
PAIRS = {
    "upper arm": (11, 13), "forearm": (13, 15), "thigh": (23, 25), "shin": (25, 27),
    "foot": (29, 31), "heel": (27, 29), "instep": (27, 31), "palm, first finger": (15, 19),
    "palm, last finger": (15, 17), "knuckles": (17, 19), "nose to ear": (0, 7), "side": (11, 23),
}
WIDTHS = {"shoulders": (11, 12), "hips": (23, 24), "ears": (7, 8)}
LIMBS = ("upper arm", "forearm", "thigh", "shin")
SURE = 0.6  # and what is measured is surer
LEANS = 1.15  # a bone lies across the view: no more than so much longer than it looks
SEEN = 0.5  # a point less sure than this is not believed
# How much each thing is held to, metres (a smaller number holds harder).
PICTURE, LENGTH, SOFT, DEPTH, ACROSS, TRUNK = 0.010, 0.004, 0.040, 0.09, 0.20, 0.03
LEANT = 0.25  # of the model's word on the trunk's lean away from the camera
FLOOR, STILL = 0.006, 0.0008  # a standing heel's height, and its way in a frame of 1/120 s
# The change of a point's way in a frame of 1/120 s that is nothing unusual: the smoothing.
BEND = {"trunk": 0.0012, "head": 0.0015, "leg": 0.0050, "arm": 0.0090, "pipe": 0.0100}
STANDS, LEAVES = 0.25, 0.45  # metres a second a foot's point goes to begin and to end standing


def _part(k):
    if k in (0, 7, 8):
        return "head"
    if k in (11, 12, 23, 24):
        return "trunk"
    return "arm" if k < 23 else "leg"


@dataclass
class Camera:
    focal: float  # pixels
    middle: tuple  # the picture's middle, pixels
    down: float  # radians it looks down

    def axes(self):
        """Right, down in the picture, and ahead, in the room's axes."""
        s, c = np.sin(self.down), np.cos(self.down)
        return np.array([[1, 0, 0], [0, -s, -c], [0, c, -s]])

    def to_room(self, v):
        """A vector of the camera's own axes (right, down, away) in the room's."""
        return np.asarray(v) @ self.axes()

    def line(self, px):
        """The line of sight through a pixel: a vector of the room one metre deep."""
        px = np.asarray(px, float)
        x, y = ((px[..., k] - self.middle[k]) / self.focal for k in (0, 1))
        return self.to_room(np.stack([x, y, np.ones_like(x)], axis=-1))

    def seen(self, p):
        """Where a point of the room is in the picture (pixels), and how deep."""
        c = np.asarray(p) @ self.axes().T
        at = c[..., :2] / c[..., 2:] * self.focal + np.asarray(self.middle)
        return at, c[..., 2]


@dataclass
class Body:
    at: np.ndarray  # (n, POINTS, 3), the room's metres; the pipe's ends NaN where there is none
    camera: Camera
    floor: float  # its height
    lengths: dict  # by name, metres
    stands: np.ndarray  # (n, 4): left heel, left toe, right heel, right toe stand
    raw: np.ndarray  # (n, 33, 3): the model's own points in the room's axes, about the hips
    off: np.ndarray  # (n, POINTS): how far from its line of sight a point ended, metres
    pipe: float  # its length, metres; NaN without one
    marked: np.ndarray  # (n, 2): the tip's and the butt's mark was seen and believed
    both: np.ndarray = None  # (n,): the left hand is on the pipe too; None: never, or not asked
    hands: tuple = ()  # metres from the butt: the right fist, and the left where it is on it too


def _mid(a, pair):
    return (a[..., pair[0], :] + a[..., pair[1], :]) / 2


def camera_of(men, stood, size):
    """How far the camera looks down: the line from his ankles to his shoulders, standing."""
    w = men[stood][..., 3:]
    up = np.nanmedian(_mid(w, (11, 12)) - _mid(w, (27, 28)), axis=0)
    return Camera(FOCAL * size[1], (size[0] / 2, size[1] / 2), float(np.arctan2(-up[2], -up[1])))


def _names():
    for name, (a, b) in PAIRS.items():
        yield name, a, b
        yield name, (a + 1 if a else 0), b + 1
    for name, (a, b) in WIDTHS.items():
        yield name, a, b


def lengths_of(men, stood, raw):
    """One length a bone, the same left and right: the middle of what the model says of both
    while he stands and is seen; a pair's width from the whole film (it is seen from the front
    or from behind at some time in it, and beside the wall he hides it), and what is never seen
    standing from the frames in which it is seen best."""
    out = {}
    for name in [*PAIRS, *WIDTHS]:
        of = []
        for n, a, b in _names():
            if n != name:
                continue
            long = np.linalg.norm(raw[:, a] - raw[:, b], axis=1)
            sure = np.minimum(men[:, a, 2], men[:, b, 2])
            good = (sure > SEEN) & np.isfinite(long)
            use = good & stood
            if name in WIDTHS:
                # (The model draws a pair in where it is side-on; its own middle of the widest.)
                if good.any():
                    of.append(np.percentile(long[good], 75))
            elif use.sum() > 0.3 * stood.sum():
                of.append(np.median(long[use]))
            elif good.sum() >= 10:
                of.append(np.median(long[good]))
        if not of:
            raise Refused(f"His {name} is in no picture of the movement well enough to be measured.")
        out[name] = float(np.mean(of))
    return out


def lengths_seen(men, first):
    """The same from a body once solved, now by the picture, which is surer than the model's
    metres (it has his foot 7 cm long): the frames in which a bone lies across the view are
    measured at the distance it was found at, the little it still leans by the model's word, and
    the middle of them is its length; left and right together, each by how often it was seen."""
    out = dict(first.lengths)
    _, deep = first.camera.seen(first.at)
    flat = first.camera.axes()[:2]
    seen = {}
    for name, a, b in _names():
        v = first.raw[:, a] - first.raw[:, b]
        lean = np.linalg.norm(v, axis=1) / np.maximum(np.hypot(*(v @ flat.T).T), 1e-6)
        good = (np.minimum(men[:, a, 2], men[:, b, 2]) > SURE) & (lean < LEANS)
        if good.sum() >= 10:
            apart = np.hypot(*(men[:, a, :2] - men[:, b, :2]).T) * (deep[:, AT[a]] + deep[:, AT[b]]) / 2
            of = float(np.median((apart * lean)[good])) / first.camera.focal
            seen.setdefault(name, []).append((of, min(good.sum(), 100)))
    for name, of in seen.items():
        out[name] = float(np.average([l for l, _ in of], weights=[w for _, w in of]))
    return out


def _bell(a, wide):
    k = int(4 * wide) or 1
    b = np.exp(-0.5 * (np.arange(-k, k + 1) / wide) ** 2)
    p = np.pad(a, [(k, k)] + [(0, 0)] * (a.ndim - 1), mode="edge")
    return np.apply_along_axis(np.convolve, 0, p, b / b.sum(), "valid")


def standing(men, fps, metre):
    """(n, 4): which of heel and toe of each foot stands, by its way in the picture. `metre`:
    pixels a metre is at his feet."""
    out = np.zeros((len(men), 4), bool)
    for i, k in enumerate((29, 31, 30, 32)):
        at = _bell(_filled(men[:, k, :2]), 3.0 * fps / 120)
        v = np.hypot(*np.gradient(at, axis=0).T) * fps / metre
        on = False
        for t in range(len(men)):
            on = v[t] < (LEAVES if on else STANDS) and men[t, k, 2] > 0.3
            out[t, i] = on
        for t in range(len(men) - 2, -1, -1):  # (the same going back: it slows down to stand)
            out[t, i] |= out[t + 1, i] and v[t] < LEAVES and men[t, k, 2] > 0.3
    return out


def _filled(a):
    a = np.array(a, float)
    for k in range(a.shape[1]):
        good = np.isfinite(a[:, k])
        if not good.any():
            raise Refused("A part of him is in no picture of the movement.")
        a[:, k] = np.interp(np.arange(len(a)), np.flatnonzero(good), a[good, k])
    return a


def _band(diag, near, far, rhs):
    """x of a matrix whose frames hang on the next (`near`) and the one after (`far`, both only
    on the diagonal of their block): two frames a block, solved down and back."""
    n, d = rhs.shape
    if n % 2:
        diag = np.concatenate([diag, np.eye(d)[None]])
        near, far = (np.concatenate([m, np.zeros((1, d))]) for m in (near, far))
        rhs = np.concatenate([rhs, np.zeros((1, d))])
    m = len(rhs) // 2
    i, j = np.arange(d), np.arange(d, 2 * d)
    big = np.zeros((m, 2 * d, 2 * d))
    big[:, :d, :d], big[:, d:, d:] = diag[0::2], diag[1::2]
    big[:, i, j] += near[0::2]
    big[:, j, i] += near[0::2]
    link = np.zeros((m, 2 * d, 2 * d))  # block k with k + 1
    link[:, i, i], link[:, j, i], link[:, j, j] = far[0::2], near[1::2], far[1::2]
    r = rhs.reshape(m, 2 * d).copy()
    back = np.zeros_like(link)
    for k in range(m):
        if k:
            big[k] -= link[k - 1].T @ back[k - 1]
            r[k] -= link[k - 1].T @ r[k - 1]
        both = np.linalg.solve(big[k], np.concatenate([link[k], r[k][:, None]], axis=1))
        back[k], r[k] = both[:, :-1], both[:, -1]
    for k in range(m - 2, -1, -1):
        r[k] -= back[k] @ r[k + 1]
    return r.reshape(-1, d)[:n]


class _Sum:
    """The normal equations as they are added up."""

    def __init__(self, n):
        d = 3 * POINTS
        self.h, self.g = np.zeros((n, d, d)), np.zeros((n, d))
        self.n = np.arange(n)

    def add(self, parts, r, w):
        """`parts`: [(point, J (n, 3))], a number `r` (n,) a frame that should be nothing, held
        by the weight `w` (n,)."""
        for a, ja in parts:
            i = slice(3 * a, 3 * a + 3)
            self.g[:, i] += (w * r)[:, None] * ja
            for b, jb in parts:
                self.h[:, i, 3 * b : 3 * b + 3] += w[:, None, None] * ja[:, :, None] * jb[:, None, :]


def _calm(r, at):
    """A thing far off is held to less (Huber): the weight of a miss `r` of the usual `at`."""
    return 1 / np.maximum(1, np.abs(r) / at)


def _weight_of(sure):
    """What is seen well holds, what is under SEEN hardly at all."""
    return np.clip((sure - 0.35) / (0.8 - 0.35), 0, 1) ** 2 + 0.0004


# The left hand is on the pipe too from where its middle is seen so near the pipe's line (metres)
# until it is seen so far from it; for so long at the least (seconds), and off it for so long; no
# farther up the pipe than so much of its length.
ON_IT, OFF_IT, ON_FOR, OFF_FOR, UP_IT = 0.055, 0.075, 0.25, 0.6, 0.75


def second_of(men, ends, cam, fps):
    """The left hand on the pipe: (the frames, its share of the pipe from the butt), or None. Read in
    the picture, where the hand is seen; where it is not, it does as when it was seen last or is next
    (nearest in time): a hand that is hidden behind him through a cut holds on."""
    (tip, _), (butt, deep) = cam.seen(ends[:, 0]), cam.seen(ends[:, 1])
    hand, line = men[:, (15, 17, 19), :2].mean(1), tip - butt
    long = np.maximum(np.hypot(*line.T), 1)
    along = np.einsum("ij,ij->i", hand - butt, line) / long**2
    off = np.abs(line[:, 0] * (hand - butt)[:, 1] - line[:, 1] * (hand - butt)[:, 0]) / long * deep / cam.focal
    # (A pipe that points at the camera has no line: every hand is near it.)
    told = np.flatnonzero((men[:, 15, 2] > SEEN) & np.isfinite(off) & (long * deep / cam.focal > 0.25))
    if not len(told):
        return None
    on, now = np.zeros(len(men), bool), False
    for i in told:
        now = off[i] < (OFF_IT if now else ON_IT) and -0.06 < along[i] < UP_IT
        on[i] = now
    nearest = told[np.abs(np.arange(len(men))[:, None] - told[None]).argmin(1)]
    on = on[nearest]
    for want, least in ((False, OFF_FOR), (True, ON_FOR)):  # (what lasts a moment is a reading that shook)
        edge = np.flatnonzero(np.diff(np.concatenate([[0], (on == want).astype(int), [0]])))
        for a, b in zip(edge[::2], edge[1::2]):
            if b - a < least * fps and (want or 0 < a and b < len(on)):
                on[a:b] = not want
    seen = on & np.isin(np.arange(len(men)), told)
    if seen.sum() < 5:
        return None
    return on, float(np.clip(np.median(along[seen]), 0.03, UP_IT))


def solve(men, stood, fps, size, marks=None, two=False):
    """The body in space. `men`: (n, 33, 6) of `body`; `stood`: the frames in which he stands
    still; `size`: the picture's; `marks`: (the blots a frame, the tip, the butt, the butt's
    colour) of the module `marks`, in the same pixels. The body is solved once by the model's
    lengths, and again by those the picture gives, with the pipe where the first says the fist is.
    `two`: what he films is held in two hands, so the left one is looked for on the pipe."""
    body = _solve(men, stood, fps, size)
    long = lengths_seen(men, body)
    pipe = None
    if marks is not None:
        found, tip, butt, butt_is = marks
        fist = fist_of(body.at)
        pipe = haft.measure(tip, butt, fist, body.camera, stood)
    if pipe is None:
        return _solve(men, stood, fps, size, long)
    pipe, share = pipe
    usual = [_usual(found, colour, end, stood) for colour, end in ((0, tip), (butt_is, butt))]
    first = body.at[:, AT[20]] - body.at[:, AT[18]]
    spine = np.stack([_mid(body.at, (AT[a], AT[a + 1])) for a in (23, 11, 7)], axis=1)
    side = body.at[:, AT[11]] - body.at[:, AT[12]] + body.at[:, AT[23]] - body.at[:, AT[24]]
    way, px = haft.directions(
        found, (0, butt_is), usual, fist, men[:, 16, 2], first, spine, side, body.camera, pipe, share, fps
    )
    ends = np.stack([fist + (1 - share) * pipe * way, fist - share * pipe * way], axis=1)
    second = second_of(men, ends, body.camera, fps) if two else None
    out = _solve(men, stood, fps, size, long, (body.at, px, ends, pipe, share, second))
    out.hands = (share * pipe,) if second is None else (share * pipe, second[1] * pipe)
    out.both = None if second is None else second[0]
    return out


def _usual(found, colour, end, stood):
    """How strong a mark is while he stands."""
    of = [min(f[colour], key=lambda c: np.hypot(c[0] - e[0], c[1] - e[1]))[3]
          for f, e, s in zip(found, end, stood) if s and f[colour] and np.isfinite(e[0])]
    return float(np.median(of)) if of else 1.0


def _solve(men, stood, fps, size, long=None, pipe=None, turns=14):
    n = len(men)
    men = np.stack([_filled(men[:, k]) for k in range(33)], axis=1)
    cam = camera_of(men, stood, size)
    raw = cam.to_room(men[..., 3:])
    long = long or lengths_of(men, stood, raw)
    # How far away he stands: where his trunk and legs are as long as the model has them.
    lines = cam.line(men[..., :2])
    steep = lines[stood, :, 2] / lines[stood, :, 1]
    up = lambda k: np.median((steep[:, k] + steep[:, k + 1]) / 2)
    tall = float(np.median((_mid(raw, (11, 12)) - _mid(raw, (27, 28)))[stood, 2]))
    away = tall / (up(11) - up(27))
    metre = cam.focal / away
    floor = away * up(27) - 0.07
    stands = standing(men, fps, metre)
    x = np.zeros((n, POINTS, 3))
    hips = _mid(lines, (23, 24))
    x[:, : len(KEPT)] = raw[:, KEPT] + (hips * away / hips[..., 1:2])[:, None]
    px = np.full((n, POINTS, 2), np.nan)
    px[:, : len(KEPT)] = men[:, KEPT, :2]
    sure = np.zeros((n, POINTS))
    sure[:, : len(KEPT)] = _weight_of(men[:, KEPT, 2])
    stick = np.nan
    if pipe is not None:
        x, px[:, TIP:], (stick, share) = pipe[0].copy(), pipe[1], pipe[3:5]
        x[:, TIP:] = pipe[2]
        sure[:, TIP:] = np.isfinite(px[:, TIP:, 0])
    px = np.where(np.isfinite(px), px, 0)
    bend = np.array([BEND[_part(k)] for k in KEPT] + [BEND["pipe"]] * 2) * (120 / fps) ** 2
    # How far the trunk leans away from the camera, by the model and mostly not believed: in his
    # turning slash it had him lean 12 degrees away from the camera whichever way he faced, in the
    # film from the front and in the one from the side. Leaning in the picture is seen.
    trunk = _mid(raw, (11, 12)) - _mid(raw, (23, 24))
    trunk = trunk[:, 1] * long["side"] / np.linalg.norm(trunk, axis=1)
    rest = np.median(trunk[stood])
    trunk = rest + LEANT * (trunk - rest)
    model = [(name, a, b) for name, a, b in _names() if name not in ("side",)]
    for turn in range(turns):
        s = _Sum(n)
        off = _picture(s, x, px, sure, cam, away)
        for name, a, b in model:
            _bone(s, x, (AT[a], AT[b]), long[name], LENGTH if name in (*LIMBS, *WIDTHS) else 2 * LENGTH)
            v = raw[:, a] - raw[:, b]
            v = v * (long[name] / np.maximum(np.linalg.norm(v, axis=1), 1e-6))[:, None]
            seen = 0.15 + np.minimum(men[:, a, 2], men[:, b, 2])
            for k, loose in enumerate((ACROSS, DEPTH, ACROSS)):
                e = np.zeros((n, 3))
                e[:, k] = 1
                r = x[:, AT[a], k] - x[:, AT[b], k] - v[:, k]
                s.add([(AT[a], e), (AT[b], -e)], r, seen / loose**2)
        for a in (11, 12):
            for b in (23, 24):
                side = long["side"] if b - a == 12 else np.hypot(long["side"], long["hips"])
                _bone(s, x, (AT[a], AT[b]), side, SOFT)
            _bone(s, x, (AT[a], AT[7 + a - 11]), 0.24, SOFT)
        if (stands & stood[:, None]).any():
            floor = float(np.median(x[:, [AT[k] for k in (29, 31, 30, 32)], 2][stands & stood[:, None]]))
        away_ = np.tile([0.0, 0.5, 0.0], (n, 1))
        r = (_mid(x, (AT[11], AT[12])) - _mid(x, (AT[23], AT[24])))[:, 1] - trunk
        parts = [(AT[11], away_), (AT[12], away_), (AT[23], -away_), (AT[24], -away_)]
        s.add(parts, r, np.full(n, 1 / TRUNK**2))
        _before(s, x)
        _floor(s, x, stands, floor)
        if pipe is not None:
            _hold(s, x, stick, share, pipe[2])
            if pipe[5] is not None:
                _grasp(s, x, (15, 17, 19), pipe[5][1], pipe[5][0] / 0.02**2)
        else:
            s.h[:, range(3 * TIP, 3 * POINTS), range(3 * TIP, 3 * POINTS)] += 1
        near, far = _time(s, x, bend, stands, fps)
        step = _band(s.h, near, far, -s.g).reshape(n, POINTS, 3)
        x += np.clip(step, -0.25, 0.25)
        if turn > 4 and np.abs(step).max() < 0.002:
            break
    if pipe is None:
        x[:, TIP:] = np.nan
    return Body(x, cam, floor, long, stands, raw, off, stick, sure[:, TIP:] > 0)


def _picture(s, x, px, sure, cam, away):
    ax = cam.axes()
    c = x @ ax.T
    off = np.zeros(x.shape[:2])
    for j in range(POINTS):
        deep = np.maximum(c[:, j, 2], 0.3)
        r, js = [], []
        for k in (0, 1):
            r.append((c[:, j, k] / deep - (px[:, j, k] - cam.middle[k]) / cam.focal) * away)
            js.append((ax[k] - (c[:, j, k] / deep)[:, None] * ax[2]) * (away / deep)[:, None])
        off[:, j] = np.hypot(*r)
        w = sure[:, j] * _calm(off[:, j], 3 * PICTURE) / PICTURE**2
        for ri, ji in zip(r, js):
            s.add([(j, ji)], ri, w)
    return off


def _bone(s, x, ends, long, held):
    d = x[:, ends[0]] - x[:, ends[1]]
    l = np.maximum(np.linalg.norm(d, axis=1), 1e-6)
    u = d / l[:, None]
    s.add([(ends[0], u), (ends[1], -u)], l - long, np.full(len(x), 1 / held**2))


def _before(s, x):
    """An arm that crosses his trunk crosses before it. (While his back is to the camera both are
    hidden and equally likely to the picture; a hand laid on one's own back is lost by this.)"""
    hips, chest = _mid(x, (AT[23], AT[24])), _mid(x, (AT[11], AT[12]))
    up = chest - hips
    side = x[:, AT[11]] - x[:, AT[12]] + x[:, AT[23]] - x[:, AT[24]]
    ahead = np.cross(side, up)
    ahead /= np.maximum(np.linalg.norm(ahead, axis=1), 1e-6)[:, None]
    side /= np.maximum(np.linalg.norm(side, axis=1), 1e-6)[:, None]
    for k in (13, 14, 15, 16):
        d = x[:, AT[k]] - chest
        far = np.sum(d * ahead, 1)
        height = np.sum((x[:, AT[k]] - hips) * up, 1) / np.sum(up * up, 1)
        near = np.clip((0.15 - np.abs(np.sum(d * side, 1))) / 0.06, 0, 1) * ((height > -0.1) & (height < 1.2))
        s.add([(AT[k], ahead), (AT[11], -ahead / 2), (AT[12], -ahead / 2)], far - 0.14,
              np.where(far < 0.14, near, 0) / 0.03**2)


def _floor(s, x, stands, floor):
    e = np.zeros((len(x), 3))
    e[:, 2] = 1
    for i, k in enumerate((29, 31, 30, 32)):
        r = x[:, AT[k], 2] - floor
        s.add([(AT[k], e)], r, (stands[:, i] | (r < 0)) / FLOOR**2)


def _time(s, x, bend, stands, fps):
    """The smoothing, and a standing point's rest: what links a frame with the next two."""
    n, d = len(x), 3 * POINTS
    near, far = np.zeros((n, d)), np.zeros((n, d))
    flat, i = x.reshape(n, d), np.arange(d)
    w = np.repeat(1 / bend**2, 3)
    r = flat[:-2] - 2 * flat[1:-1] + flat[2:]
    for k, c in enumerate((1, -2, 1)):
        s.g[k : n - 2 + k] += c * w * r
        s.h[k : n - 2 + k, i, i] += c * c * w
    near[0 : n - 2] += -2 * w
    near[1 : n - 1] += -2 * w
    far[0 : n - 2] += w
    rest = np.zeros((n - 1, d))
    for a, k in enumerate((29, 31, 30, 32)):
        both = stands[:-1, a] & stands[1:, a]
        rest[:, 3 * AT[k] : 3 * AT[k] + 3] = both[:, None] / (STILL * 120 / fps) ** 2
    r = flat[1:] - flat[:-1]
    s.g[1:] += rest * r
    s.g[:-1] -= rest * r
    s.h[1:, i, i] += rest
    s.h[:-1, i, i] += rest
    near[:-1] -= rest
    return near, far


def fist_of(x):
    """The middle of the fist that holds the pipe: the right wrist and knuckles."""
    return (x[:, AT[16]] + x[:, AT[18]] + x[:, AT[20]]) / 3


def _hold(s, x, long, share, first):
    """The pipe has its length, the fist its place on it, and it stays on the side of the
    picture's plane on which `haft` found it (`first`: its ends there)."""
    for k in range(3):
        e = np.zeros((len(x), 3))
        e[:, k] = 1
        r = x[:, TIP, k] - x[:, BUTT, k] - (first[:, 0, k] - first[:, 1, k])
        s.add([(TIP, e), (BUTT, -e)], r, np.full(len(x), 1 / 0.06**2))
    _bone(s, x, (TIP, BUTT), long, 0.3 * LENGTH)
    _grasp(s, x, (16, 18, 20), share, np.full(len(x), 1 / 0.02**2))


def _grasp(s, x, hand, share, held):
    """The middle of a fist at its share of the pipe from the butt, held to it by `held` (n,)."""
    fist = sum(x[:, AT[j]] for j in hand) / 3
    for k in range(3):
        e = np.zeros((len(x), 3))
        e[:, k] = 1
        r = x[:, BUTT, k] * (1 - share) + x[:, TIP, k] * share - fist[:, k]
        parts = [(BUTT, e * (1 - share)), (TIP, e * share)] + [(AT[j], -e / 3) for j in hand]
        s.add(parts, r, held)
