"""From what was followed to a `[blow]` row: the four moments, and the weapon at six of them.

Everything is in the picture's pixels until the last step: `men` (n, 33, 6) of `body`, the tip and
the butt (n, 2) of `marks`, NaN where not found. The row's terms are those of the head of
assets/content/grips.toml. What one camera cannot see is the game's own row's (`like`).
"""
from dataclasses import dataclass, field

import numpy as np

import body
from cut import Refused

FIST = (16, 18, 20)  # the right wrist and the knuckles of its first and last finger
KEYS = (0.40, 0.80, 1.00, 1.50, 2.00, 2.45)
# A cast ends its part 1 where its shock leaves: the head is on the ground THERE, and the part to
# the moment 2 is how long it lies (grips.toml, the slam). Such a row keeps the game's own times.
LANDS_AT_ONE = ("slam",)
# A share of the movement's fastest: under it the tip is not under way yet, or not any more.
STARTS, TURNS, THROUGH, RESTS = 0.075, 0.15, 0.20, 0.075
SHORT = 0.06  # seconds a mark may be hidden before the hand is asked where the haft points
LEAST_SPEED = 6.0  # pipe's lengths a second: a slower tip is no blow
# Arm's lengths the hands go in the cut itself: less is no blow. His four filmed blows read 1.24 to
# 1.49, the pipe turned about at the hip after one 0.02 (its marks, half hidden, jumped as fast as a
# blow does); of the game's own rows the sweep's goes least, 0.38.
LEAST_TRAVEL = 0.20


@dataclass
class Fit:
    moments: list  # four frames of the piece
    keys: list  # dicts: t, at, to, edge, turn, lean, slide, frame, seen
    long: float  # the pipe in the picture, pixels
    off_wall: float  # degrees he stood off the wall's line; NaN: could not be told
    filled: int
    from_hand: int
    travel: float  # arm's lengths his hands go in the cut
    notes: list = field(default_factory=list)


def fill(a):
    """The gaps in a straight line between their neighbours."""
    a = np.array(a, float)
    flat = a.reshape(len(a), -1)
    for k in range(flat.shape[1]):
        known = np.flatnonzero(np.isfinite(flat[:, k]))
        if not len(known):
            raise Refused("A part of him or of the pipe is in no picture of the movement.")
        flat[:, k] = np.interp(np.arange(len(a)), known, flat[known, k])
    return a


def _windows(a, k):
    p = np.pad(a, [(k, k)] + [(0, 0)] * (a.ndim - 1), mode="edge")
    return np.stack([p[i : i + len(a)] for i in range(2 * k + 1)])


def smooth(a, wide):
    """The middle of five, then a bell of `wide` frames: a jump of one frame leaves nothing."""
    k = max(1, int(4 * wide))
    bell = np.exp(-0.5 * (np.arange(-k, k + 1) / wide) ** 2)
    a = np.median(_windows(np.asarray(a, float), 2), axis=0)
    return np.tensordot(bell / bell.sum(), _windows(a, k), axes=1)


def speed(a, fps):
    v = np.gradient(smooth(a, 2.0 * fps / 120), axis=0) * fps
    return np.hypot(v[:, 0], v[:, 1]) if v.ndim == 2 else np.abs(v)


def off_the_wall(tip, butt, first, last):
    """The pipe is as long as it is: in a cut beside the wall it stays as long in the picture, and
    in one that comes at the camera it is short where it points there. Degrees, from its shortest
    and its longest in the cut (`first` to `last`); NaN when it hardly turned in it. A cut that
    was good to the eye reads up to 30 so: his swing is no flat plate."""
    d = (tip - butt)[first : last + 1]
    d = d[np.isfinite(d[:, 0])]
    if len(d) < 12 or np.ptp(np.unwrap(np.arctan2(d[:, 1], d[:, 0]))) < 1.0:
        return float("nan")
    short, long = np.percentile(np.hypot(d[:, 0], d[:, 1]), (10, 90))
    return float(np.degrees(np.arccos(short / long)))


def haft(men, tip, butt, fps):
    """The haft's angle in the picture, unwound, degrees (0 the picture's right, 90 up); which
    frames were seen (both marks), and which read from the hand and the tip alone."""
    n = len(tip)
    fist = men[:, FIST, :2].mean(1)
    angle = lambda d: np.degrees(np.arctan2(-d[:, 1], d[:, 0]))
    both, one = angle(tip - butt), angle(tip - fist)
    seen = np.isfinite(both)
    hand = np.zeros(n, bool)
    gaps = np.flatnonzero(np.diff(np.concatenate([[0], ~seen, [0]]).astype(int)))
    for a, b in zip(gaps[::2], gaps[1::2]):
        if b - a > SHORT * fps:
            hand[a:b] = np.isfinite(one[a:b])
    got = np.where(seen, both, np.where(hand, one, np.nan))
    known = np.flatnonzero(np.isfinite(got))
    if len(known) < 0.4 * n:
        raise Refused(
            "The pipe's marks were found in less than half of the movement: is the blue tip on, "
            "is there light on it, does the picture hold the whole swing?"
        )
    got[known] = np.degrees(np.unwrap(np.radians(got[known])))
    return fill(got), seen, hand


def _last_under(v, peak, least):
    under = np.flatnonzero(v[:peak] < least)
    return int(under[-1]) + 1 if len(under) else 0


def _first_under(v, peak, least):
    under = np.flatnonzero(v[peak:] < least)
    return peak + int(under[0]) if len(under) else len(v) - 1


def moments(men, tip, butt, angle, fps, like, long):
    """The frames of the blow's parts 0 to 3, from the tip's speed (a share of its fastest); was
    its end found; and the cut's first and last frame, which a cast's parts do not say."""
    fist = men[:, FIST, :2].mean(1)
    whole = fill(tip)
    v, hand = speed(whole, fps), speed(fist, fps)
    # (The wind-up may whip the tip as fast as the cut does; the hands are fast in the cut only.)
    top = int((v + 2 * hand).argmax())
    near = slice(max(0, top - round(0.1 * fps)), top + round(0.1 * fps) + 1)
    top = near.start + int(v[near].argmax())
    if v[top] < LEAST_SPEED * long:
        raise Refused("The pipe is moved in it, and not fast enough for a blow.")
    start = _first_start(v, top, fps)
    # The tip's speed about the hands is the haft's turning: it says when the cut begins better
    # than its speed in the room, for the hands are on their way before. A thrust has none.
    turn = speed(np.radians(angle), fps)
    swung = np.ptp(angle[max(0, top - round(0.25 * fps)) : top + round(0.1 * fps)]) > 60
    way = turn if swung else v
    peak = near.start + int(way[near].argmax())
    begins = max(start + 1, _last_under(way, peak, TURNS * way[near].max()))
    through = max(begins + 1, _first_under(v, top, THROUGH * v[top]))
    cut = begins, through
    if like in LANDS_AT_ONE:
        lies = through + int(np.argmax(v[through:] > RESTS * v[top] * 1.5)) if through < len(v) - 2 else 0
        begins, through = through, max(through + 2, lies)
    end, back = _end(men, v, fist, through, start, v[top], fps)
    return [start, begins, through, end], back, cut


def _first_start(v, top, fps):
    """The end of the stillness at the piece's beginning."""
    over = np.flatnonzero(v[:top] > STARTS * v[top])
    return max(0, int(over[0]) if len(over) else 0)


def _end(men, v, fist, through, start, top, fps):
    """He is back: the hands by where they started, the trunk up again, the tip at rest or as
    near it as it comes before it goes on. (frame, was it found)"""
    sho = men[:, body.SHOULDERS, :2].mean(1)
    hip = men[:, body.HIPS, :2].mean(1)
    torso = np.hypot(*(sho[start] - hip[start]))
    home = np.hypot(*(fist - fist[start]).T) < 0.6 * torso
    up = np.hypot(*(sho - sho[start]).T) < 0.35 * torso
    slow = v < RESTS * top
    low = np.r_[False, (v[1:-1] <= v[:-2]) & (v[1:-1] <= v[2:]), True]
    quiet = v < 0.01 * top
    fits = np.flatnonzero(home & up & ((slow & low) | quiet))
    fits = fits[fits > through + round(0.15 * fps)]
    return (int(fits[0]), True) if len(fits) else (len(v) - 1, False)


def _at(row, t, key, still):
    """The game's own row at a moment, straight between its keys."""
    ts = [k["t"] for k in row["keys"]]
    v = np.array([np.atleast_1d(k.get(key, still)) for k in row["keys"]], float)
    out = np.array([np.interp(t, ts, v[:, i]) for i in range(v.shape[1])])
    return out if len(out) > 1 else float(out[0])


def _unit(v):
    n = np.linalg.norm(v)
    return v / n if n > 1e-6 else v


def frame_of(moments, t):
    k = min(2, int(t))
    return round(moments[k] + (t - k) * (moments[k + 1] - moments[k]))


def hands(men, marks4, two):
    """The fist from the shoulders' middle (from the right shoulder for a weapon of one hand) in
    arm's lengths, right and down in the picture, of every frame."""
    px = men[..., :2]
    ends = lambda a, b: np.hypot(*(px[:, a] - px[:, b]).T)
    fist = px[:, FIST].mean(1)
    arm = ends(12, 14) + ends(14, 16) + np.hypot(*(px[:, 16] - fist).T)
    arm = np.percentile(arm[marks4[0] : marks4[3] + 1], 95)
    return (fist - (px[:, body.SHOULDERS].mean(1) if two else px[:, 12])) / arm


def travel(at, first, last):
    """The way between the two places of `at`, `first` to `last`, that are furthest apart."""
    way = smooth(at[first : last + 1], 2.0)
    return float(max(np.hypot(*(way - p).T).max() for p in way))


def row_of(men, at, angle, seen, marks4, row, like, view, right, fps):
    """The keys. `at`: `hands`. `right`: 1 when he faces the picture's right (side view); in the
    front view the outward of his right hand is the picture's left."""
    px = men[..., :2]
    sho = px[:, body.SHOULDERS].mean(1)
    hip = px[:, body.HIPS].mean(1)
    across = right if view == "side" else -1
    at = at * (across, -1)
    lean = np.degrees(np.arctan2((sho - hip)[:, 0] * right, -(sho - hip)[:, 1]))
    k = max(1, round(0.025 * fps))
    middle = lambda a, i: np.median(a[max(0, i - k) : i + k + 1], axis=0)
    unseen, seen_axis = (1, 0) if view == "side" else (0, 1)
    top = slice(marks4[1], marks4[2] + 1) if like not in LANDS_AT_ONE else slice(marks4[0], marks4[1] + 1)
    # The sense the haft turns in through the cut, seen with the axis (forward or outward) right.
    sense = np.sign((angle[top.stop - 1] - angle[top.start]) * across) or -1.0
    times = [q["t"] for q in row["keys"]] if like in LANDS_AT_ONE else KEYS
    edged = "edge" in row["keys"][0]
    keys = []
    for t in times:
        i = frame_of(marks4, t)
        p, a = middle(at, i), np.radians(middle(angle, i))
        own_at, own_to = _at(row, t, "at", 0), _unit(_at(row, t, "to", 0))
        place, to = np.zeros(3), np.zeros(3)
        place[seen_axis], place[2], place[unseen] = p[0], p[1], own_at[unseen]
        flat = np.sqrt(max(0.0, 1 - own_to[unseen] ** 2))
        to[seen_axis], to[2], to[unseen] = flat * np.cos(a) * across, flat * np.sin(a), own_to[unseen]
        far = np.linalg.norm(place)
        if far > 1.29:
            place *= 1.29 / far
        # The edge leads the cut: across the haft, in the plane it was seen to turn in.
        way = np.zeros(3)
        way[seen_axis], way[2] = -to[2] * sense, to[seen_axis] * sense
        own_lean = _at(row, t, "lean", 0)
        keys.append(
            {
                "t": t,
                "at": place,
                "to": _unit(to),
                "edge": _unit(way) if edged else None,
                "turn": _at(row, t, "turn", 0),
                "lean": float(np.clip(middle(lean, i), -75, 75)) if view == "side" else own_lean,
                "slide": _at(row, t, "slide", 0),
                "frame": i,
                "seen": bool(seen[i]),
                "angle": float(np.degrees(a)),
            }
        )
    return keys


def fit(men, tip, butt, fps, row, like, view, right):
    men = fill(men)
    long = float(np.nanpercentile(np.hypot(*(tip - butt).T), 80))
    angle, seen, hand = haft(men, tip, butt, fps)
    four, back, cut = moments(men, tip, butt, angle, fps, like, long)
    at = hands(men, four, row.get("two"))
    went = travel(at, *cut)
    if went < LEAST_TRAVEL:
        raise Refused(
            "His hands stayed in one spot while the pipe turned (as when it is put away after a blow), and a "
            "blow carries them along."
        )
    keys = row_of(men, at, angle, seen, four, row, like, view, right, fps)
    turned = off_the_wall(tip, butt, *four[1:3])
    own = slice(four[0], four[3] + 1)
    out = Fit(four, keys, long, turned, int((~seen[own] & ~hand[own]).sum()), int(hand[own].sum()), went)
    if not back:
        out.notes.append("he did not come back to where he began: its end is where the piece ends")
    return out
