"""From the body in space (`solid`) to a clip of the game: 21 rotations a frame and the hips' way.

A clip's frame is what scripts/art/clips.py writes and crates/gm-model/src/clips.rs reads: each
bone's turn from the T-pose against its parent's, in the game's axes (x ahead, y to the left, z
up), and the hips' way from the T-pose in hips' heights. The room of `solid` has the same axes; it
is turned about the upright once, so that he faces ahead while he stands.

The points give where bones lie, so directions are measured; a turn about a bone's own length is
only known where something stands off it: an upper arm's and a thigh's by the joint below when
that is bent, the holding hand's by the pipe. What is not known is left as the T-pose has it.
"""
import sys
from dataclasses import replace
from pathlib import Path

import numpy as np

import solid
from solid import AT, BUTT, TIP

# (The repo's scripts/art, or where take.sh puts it in the image.)
for near in ("/art", *(str(up / "art") for up in Path(__file__).resolve().parents)):
    if Path(near, "clips.py").is_file():
        sys.path.insert(0, near)
        break
import clips  # noqa: E402  scripts/art/clips.py: the clip files' one writer in Python

BONE = {name: i for i, name in enumerate(clips.BONES)}
PIVOT = np.array(clips.PIVOTS, float)
HIPS_UP = PIVOT[0][2]
LEG = PIVOT[BONE["thigh_l"]][2] - PIVOT[BONE["foot_l"]][2]  # hip joint to ankle, the game's units
PROP = np.array(clips.PROP["across"])  # where a blade points in the right hand
FLIP = np.array([1.0, -1.0, 1.0])  # the same of the left one, whose thumb is to the tip as well
FPS = 30  # every clip of the game has it
X, Y, Z = np.eye(3)
# The trunk's lean, shared: the hips take half of it, the spine all, the chest what is left, so
# that the neck comes out where the shoulders say.
HIPS_LEAN, CHEST_LEAN = 0.5, 1.28
WRIST = np.radians(80)  # a hand bends no further from its forearm
# How far an upper arm and a thigh turn about themselves from where the least turn has them, and
# a foot from the knee; and the sine of half of what a free hand turns against its forearm.
ARM_TURNS, LEG_TURNS, FOOT_TURNS, HAND_TURNS = np.radians(110), np.radians(50), np.radians(60), 0.5


def unit(v):
    return v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-9)


def across(v, u):
    """What of `v` is square to the direction `u`."""
    return v - np.sum(v * u, axis=-1, keepdims=True) * u


def frame(first, near, order):
    """Rotations whose axis `order[0]` is `first` and whose `order[1]` is as near `near` as it can
    be: "zy" keeps z and brings y near."""
    a, b = (("xyz".index(c)) for c in order)
    c = 3 - a - b
    m = np.zeros((*np.shape(first), 3))
    u = unit(first)
    v = unit(across(near, u))
    m[..., :, a], m[..., :, b] = u, v
    sign = 1 if (a, b) in ((0, 1), (1, 2), (2, 0)) else -1
    m[..., :, c] = sign * np.cross(u, v)
    return m


def quat(m):
    """(x, y, z, w) of rotation matrices, by the largest of the four so that none is lost."""
    m = np.asarray(m)
    t = np.stack([m[..., 0, 0], m[..., 1, 1], m[..., 2, 2]], -1)
    s = t.sum(-1)
    four = np.stack([1 + 2 * t[..., k] - s for k in range(3)] + [1 + s], -1)
    k = four.argmax(-1)
    out = np.zeros((*m.shape[:-2], 4))
    d = [m[..., 2, 1] - m[..., 1, 2], m[..., 0, 2] - m[..., 2, 0], m[..., 1, 0] - m[..., 0, 1]]
    p = [m[..., 1, 0] + m[..., 0, 1], m[..., 2, 0] + m[..., 0, 2], m[..., 2, 1] + m[..., 1, 2]]
    rows = {0: (four[..., 0], p[0], p[1], d[0]), 1: (p[0], four[..., 1], p[2], d[1]),
            2: (p[1], p[2], four[..., 2], d[2]), 3: (d[0], d[1], d[2], four[..., 3])}
    for i, r in rows.items():
        out = np.where((k == i)[..., None], np.stack(r, -1), out)
    return unit(out)


def about(axis, angle):
    """The rotation about a direction, by angles (radians)."""
    axis, angle = np.broadcast_to(axis, (*np.shape(angle), 3)), np.asarray(angle)[..., None, None]
    x, y, z = np.moveaxis(axis, -1, 0)
    o = np.zeros_like(x)
    k = np.stack([np.stack([o, -z, y], -1), np.stack([z, o, -x], -1), np.stack([-y, x, o], -1)], -2)
    return np.eye(3) + np.sin(angle) * k + (1 - np.cos(angle)) * (k @ k)


def least(a, b):
    """The least rotation that takes the direction `a` to `b`."""
    a, b = unit(np.broadcast_to(a, np.shape(b))), unit(b)
    c = np.cross(a, b)
    s = np.linalg.norm(c, axis=-1)
    d = np.sum(a * b, axis=-1)
    axis = np.where(s[..., None] > 1e-6, c / np.maximum(s, 1e-9)[..., None], Z)
    return about(axis, np.arctan2(s, d))


def turned(m, v):
    return np.einsum("...ij,...j->...i", m, np.asarray(v, float))


def share(m, part):
    """A part of the turns `m`: one for all, or each its own."""
    q = quat(m)
    q = np.where(q[..., 3:] < 0, -q, q)
    s = np.linalg.norm(q[..., :3], axis=-1)
    return about(unit(q[..., :3] + 1e-12), part * 2 * np.arctan2(s, q[..., 3]))


def twist(m, axis):
    """The turn of `m` about its own axis `axis` (a direction of the bone), radians."""
    q = quat(m)
    return 2 * np.arctan2(np.sum(q[..., :3] * axis, -1), q[..., 3])


def eased(value, weight, wide=8.0):
    """A number over time by how much each frame's is worth, smoothly; nothing where none is."""
    return solid._bell(value * weight, wide) / (solid._bell(weight, wide) + 0.02)


def hinge(upper, lower, plain, fold, most):
    """The turn of a bone about its length from the joint below it: where that is bent, `fold`
    (the bone's x, + or -) points the way the lower bone folds; where it is straight, `plain`'s
    turn, and between the two smoothly in time. `plain`: the bone laid along `upper` by the least
    turn from its parent; no further from it than `most`, as a joint goes: past that the points
    are wrong, and a bone would spin about itself in one frame."""
    off = across(unit(lower), unit(upper))
    want = fold * unit(off)
    x, side = plain[..., :, 0], np.cross(unit(upper), plain[..., :, 0])
    angle = held(np.arctan2(np.sum(want * side, -1), np.sum(want * x, -1)), most)
    w = np.clip((np.linalg.norm(off, axis=-1) - 0.17) / 0.35, 0, 1) ** 2
    return about(unit(upper), eased(angle, w)) @ plain


def held(angle, most):
    """Angles kept within `most` either way, each from the side the one before it was on: what
    turns past the end stays at that end and does not come round at the other."""
    out, last = np.zeros(len(angle)), 0.0
    for i, a in enumerate(angle):
        a += 2 * np.pi * np.round((last - a) / (2 * np.pi))
        out[i] = last = np.clip(a, -most, most)
    return out


def heading(way, near, most):
    """A level direction, no further than `most` from `near` and smooth: a foot that points at the
    floor has hardly one, and there it is the knee's (`near`)."""
    near = unit(near * [1, 1, 0])
    long = np.hypot(way[:, 0], way[:, 1])
    angle = np.arctan2(near[:, 0] * way[:, 1] - near[:, 1] * way[:, 0], np.sum(near * way, 1))
    w = np.clip(long / np.linalg.norm(way, axis=1) / 0.7, 0, 1) ** 2
    return turned(about(Z, eased(held(angle, most), w, 3.0)), near)


def facing(at):
    """The hips' heading, radians from the room's x, over time (unwrapped)."""
    d = at[:, AT[23]] - at[:, AT[24]]
    return np.unwrap(np.arctan2(-d[:, 0], d[:, 1]))


def rotations(body, stood):
    """(n, 21, 3, 3): each bone's turn in the room, from the T-pose; and what is told of them."""
    p = body.at
    n = len(p)
    ends = lambda a, b: p[:, AT[b]] - p[:, AT[a]]
    mid = lambda a, b: (p[:, AT[a]] + p[:, AT[b]]) / 2
    g = np.zeros((n, len(clips.BONES), 3, 3))
    put = lambda name, m: g.__setitem__((slice(None), BONE[name]), m)
    trunk = unit(mid(11, 12) - mid(23, 24))
    lean = least(Z, trunk)
    hips = frame(turned(share(lean, HIPS_LEAN), Z), ends(24, 23), "zy")
    chest = frame(turned(share(lean, CHEST_LEAN), Z), ends(12, 11), "zy")
    put("hips", hips)
    put("chest", chest)
    put("spine", hips @ share(np.swapaxes(hips, 1, 2) @ chest, 0.5))
    ears = mid(7, 8)
    head = frame(p[:, AT[0]] - ears, ends(8, 7), "xy")
    # (His nose is under his ears' line: how much, he says while he stands and looks ahead.)
    dip = np.arcsin(np.clip(head[:, 2, 0], -1, 1))
    head = head @ about(Y, np.full(n, np.median(dip[stood])))
    put("head", head)
    put("neck", chest @ share(np.swapaxes(chest, 1, 2) @ head, 0.5))
    told = {}
    for s, side, k in (("l", 1.0, 0), ("r", -1.0, 1)):
        put("clavicle_" + s, chest)
        out = side * Y
        upper, fore = ends(11 + k, 13 + k), ends(13 + k, 15 + k)
        arm = hinge(upper, fore, least(turned(chest, out), upper) @ chest, 1, ARM_TURNS)
        low = least(turned(arm, out), fore) @ arm
        put("upper_arm_" + s, arm)
        palm = (p[:, AT[17 + k]] + p[:, AT[19 + k]]) / 2 - p[:, AT[15 + k]]
        if s == "r" and np.isfinite(body.pipe):
            hand = _holding(p[:, TIP] - p[:, BUTT], palm, fore)
        else:
            # (The model's knuckles shake: this hand's turn is held to a wrist's, and smooth.)
            rel = quat(np.swapaxes(low, 1, 2) @ frame(side * palm, ends(17 + k, 19 + k), "yx"))
            rel = np.where(rel[:, 3:] < 0, -rel, rel)
            tilt, long = rel[:, :3], np.linalg.norm(rel[:, :3], axis=1)
            tilt = tilt * np.minimum(1, HAND_TURNS / np.maximum(long, 1e-6))[:, None]
            tilt = solid._bell(tilt, 6.0)
            long = np.linalg.norm(tilt, axis=1)
            hand = low @ about(unit(tilt + 1e-12), 2 * np.arcsin(np.clip(long, 0, 1)))
            if s == "l" and body.both is not None:  # (it is on the pipe too)
                told["both"] = _held(body.both, 12, 5.0)
                hand = _part_way(hand, _holding(p[:, TIP] - p[:, BUTT], palm, fore, True), told["both"])
        hand, told["wrist " + s] = _wrist(hand, low, out)
        if s == "l" and "both" in told:  # (where a wrist is at its end the hand would snap round)
            hand = low @ _calmed(np.swapaxes(low, 1, 2) @ hand, 5.0)
        # A forearm turns with its hand: half of the hand's turn about it lies in it.
        roll = twist(np.swapaxes(low, 1, 2) @ hand, out)
        roll = solid._bell(held(roll, np.radians(150)), 2.0)
        put("forearm_" + s, low @ about(out, roll / 2))
        put("hand_" + s, hand)
        thigh, shin = ends(23 + k, 25 + k), ends(25 + k, 27 + k)
        put("thigh_" + s, hinge(thigh, shin, least(turned(hips, -Z), thigh) @ hips, -1, LEG_TURNS))
        t = g[:, BONE["thigh_" + s]]
        put("shin_" + s, least(turned(t, -Z), shin) @ t)
        sole = ends(29 + k, 31 + k)
        up = np.arctan2(sole[:, 2], np.hypot(sole[:, 0], sole[:, 1]))
        flat = np.median(up[body.stands[:, 2 * k] & body.stands[:, 2 * k + 1]]) if (
            body.stands[:, 2 * k] & body.stands[:, 2 * k + 1]).any() else np.median(up[stood])
        level = heading(sole, t[..., 0], FOOT_TURNS)
        foot = frame(level, np.cross(Z, level), "xy") @ about(Y, -(up - flat))
        put("foot_" + s, foot)
        put("toe_" + s, foot)
    return g, told


def _calmed(m, wide):
    """Turns over time through a bell of `wide` pictures."""
    q = quat(m)
    for i in range(1, len(q)):
        q[i] *= np.sign(np.sum(q[i] * q[i - 1])) or 1.0
    x, y, z, w = np.moveaxis(unit(solid._bell(q, wide)), -1, 0)
    return about(unit(np.stack([x, y, z], -1) + 1e-12), 2 * np.arctan2(np.sqrt(x * x + y * y + z * z), w))


def _part_way(a, b, w):
    """The turns between `a` and `b`, by the weights `w` (n,)."""
    return a @ share(np.swapaxes(a, 1, 2) @ b, w)


def _holding(haft, palm, fore, left=False, wide=10.0):
    """A hand round the pipe, its thumb to the tip: a blade held as the game holds it lies along the
    pipe. How the hand lies round it, his knuckles and his forearm say, but not where one of them
    points along it, and not in every picture: there the edge would turn over in a frame. So that is
    taken as an angle from a direction that is carried along with the pipe, unwrapped, and smooth by
    how well it is known (`wide`, pictures)."""
    u, near = unit(haft), 0.5 * unit(palm) + 0.5 * unit(fore)
    zero = np.zeros_like(u)
    zero[0] = unit(across(near[0], u[0]) + 1e-6 * across(X + 0.5 * Z, u[0]))
    step = least(u[:-1], u[1:])
    for i in range(1, len(u)):
        zero[i] = unit(across(step[i - 1] @ zero[i - 1], u[i]))
    angle = np.arctan2(np.sum(np.cross(zero, near) * u, 1), np.sum(zero * near, 1))
    sure = np.linalg.norm(across(near, u), axis=1) ** 2
    last = angle[0]
    for i in range(1, len(angle)):  # (unwrapped past what is hardly known: that says no way round)
        angle[i] += 2 * np.pi * np.round((last - angle[i]) / (2 * np.pi))
        last += (angle[i] - last) * min(1.0, 4 * sure[i])
    angle = solid._bell(angle * sure, wide) / (solid._bell(sure, wide) + 1e-9)
    a = frame(PROP * FLIP, Y, "xy") if left else frame(PROP, -Y, "xy")
    return frame(u, turned(about(u, angle), zero), "xy") @ a.T


def _wrist(hand, low, out):
    """The hand kept within what a wrist does; how far it was bent, degrees."""
    rel = np.swapaxes(low, 1, 2) @ hand
    way = turned(rel, out)
    bend = np.arccos(np.clip(way @ out, -1, 1))
    back = about(unit(np.cross(way, out) + 1e-9), np.maximum(bend - WRIST, 0))
    rel = np.where((bend > WRIST)[:, None, None], back @ rel, rel)
    return low @ rel, np.degrees(bend)


# A blade of the game before the game's own bodies: how far before the middle of the trunk it
# passes, how wide the trunk is there, and how long the blade is from the palm, its units.
FRONT, WIDE, BLADE, PALM = 7.0, 7.0, 26.0, clips.PALM


def cleared(g):
    """What he holds passes before him, and a body of the game is thicker than he is: the hand is
    brought forward by as much as the blade needs, smoothly, and the arm bent to it. (The game
    takes a weapon out of a body by itself, but a frame at a time and the nearest way, which is
    now over the shoulder and now under the arm.) -> how far, (n,)."""
    at = placed(g, np.zeros((len(g), 3)))
    chest, hand = g[:, BONE["chest"]], g[:, BONE["hand_r"]]
    middle, up = (at[:, BONE["neck"]] + at[:, 0]) / 2, at[:, BONE["neck"]] - at[:, 0]
    palm = at[:, BONE["hand_r"]] + turned(hand, -Y * PALM)
    ahead, side = chest[..., 0], chest[..., 1]
    need = np.zeros(len(g))
    for far in np.linspace(0, BLADE, 14):
        d = palm + far * turned(hand, PROP) - middle
        high = np.sum(d * up, 1) / np.sum(up * up, 1)
        on = np.clip((WIDE + 2 - np.abs(np.sum(d * side, 1))) / 2, 0, 1) * (np.abs(high) < 0.55)
        need = np.maximum(need, on * (FRONT - np.sum(d * ahead, 1)))
    need = np.minimum(_over(need), 1.3 * FRONT)
    moved = need > 0.05
    _reach(g, at, "r", at[:, BONE["hand_r"]] + need[:, None] * ahead, moved)
    return need


def _reach(g, at, s, to, where):
    """The arm `s` bent so that its wrist is at `to`, the elbow on the side it was on, in the frames
    `where`. `at`: the pivots. -> how far `to` is beyond the arm, the game's units (n,)."""
    a, b = BONE["upper_arm_" + s], BONE["forearm_" + s]
    out = 1.0 if s == "l" else -1.0
    lengths = [np.linalg.norm(PIVOT[j] - PIVOT[i]) for i, j in ((a, b), (b, BONE["hand_" + s]))]
    to = to - at[:, a]
    far = np.linalg.norm(to, axis=1)
    long = np.clip(far, 2.0, 0.998 * sum(lengths))
    # (An elbow on the line from shoulder to wrist is on no side of it: there it hangs down and out,
    # and it comes to that and goes from it smoothly.)
    u, elbow = unit(to), at[:, b] - at[:, a] + 1.5 * turned(g[:, BONE["chest"]], [0, 0.5 * out, -1])
    along = (lengths[0] ** 2 - lengths[1] ** 2 + long**2) / (2 * long)
    off = np.sqrt(np.maximum(lengths[0] ** 2 - along**2, 0))
    knee = along[:, None] * u + off[:, None] * unit(across(elbow, u))
    upper = least(out * g[:, a][..., 1], knee) @ g[:, a]
    lower = least(out * g[:, b][..., 1], long[:, None] * u - knee) @ g[:, b]
    g[where, a], g[where, b] = upper[where], lower[where]
    return np.maximum(far - 0.998 * sum(lengths), 0)


NEAREST = 3.4  # the least from palm to palm on a haft, the game's units: its fists are broad


def both_on(g, body, told):
    """While his left hand is on the pipe too, both hands of the game's body are where his were,
    measured from the middle between the shoulders, and the left one is on the weapon as far from the
    right one as his was. (The rig is a hand broader at the shoulders than he is: by the turns of his
    arms alone its hands would pass each other and hold air.) What an arm is short of, its shoulder
    comes forward for, as his does; what is short even so, the weapon comes to."""
    apart = (body.hands[1] - body.hands[0]) * told["size"]
    apart = np.sign(apart) * max(abs(apart), NEAREST)
    w, p, zero = told["both"], body.at, np.zeros((len(g), 3))
    on = w > 0.01
    hand = {s: g[:, BONE["hand_" + s]] for s in "rl"}
    grip = {"r": turned(hand["r"], -Y * PALM), "l": turned(hand["l"], Y * PALM)}  # wrist to palm
    middle = lambda a, i, j: (a[:, i] + a[:, j]) / 2
    his = (p[:, AT[16]] - middle(p, AT[11], AT[12])) * told["size"]

    def wrists(at, right):
        palm = right + grip["r"] + apart * turned(hand["r"], PROP)
        return {"r": right, "l": palm - grip["l"]}

    def bent(want):
        at = placed(g, zero)
        for s in "rl":
            _shoulder(g, at, s, want[s], w)
        at = placed(g, zero)
        return at, np.stack([_reach(g.copy(), at, s, want[s], on) * w for s in "rl"])

    at = placed(g, zero)
    was = {s: at[:, BONE["hand_" + s]].copy() for s in "rl"}
    right = middle(at, BONE["upper_arm_l"], BONE["upper_arm_r"]) + his
    at, short = bent(wrists(at, right))
    told["short"] = short.max(0)
    for _ in range(3):
        if short.max() < 0.05:
            break
        for s, of in zip("rl", short):
            way = unit(at[:, BONE["upper_arm_" + s]] + 6.0 * g[:, BONE["chest"]][..., 0] - right)
            right = right + _over(of)[:, None] * way
        short = np.stack([_reach(g.copy(), at, s, to, on) * w for s, to in wrists(at, right).items()])
    for s, to in wrists(at, right).items():
        _reach(g, at, s, was[s] + w[:, None] * (to - was[s]), on)
    told["hands"] = (body.hands[0] * told["size"], body.hands[0] * told["size"] + apart)


FORWARD = np.radians(32)  # how far a shoulder comes round for a reach


def _shoulder(g, at, s, to, w):
    """The clavicle turned towards `to` by as little as brings the arm there, smoothly in time."""
    c, a, b = (BONE[n + s] for n in ("clavicle_", "upper_arm_", "forearm_"))
    long = sum(np.linalg.norm(PIVOT[j] - PIVOT[i]) for i, j in ((a, b), (b, BONE["hand_" + s])))
    arm = at[:, a] - at[:, c]
    axis = unit(np.cross(arm, to - at[:, c]) + 1e-9)
    steps = np.linspace(0, 1, 12)
    left = np.stack([np.linalg.norm(at[:, c] + turned(about(axis, np.full(len(g), k * FORWARD)), arm) - to, axis=1)
                     for k in steps], 1)  # fmt: skip
    enough = left < 0.97 * long
    need = np.where(enough.any(1), steps[enough.argmax(1)], 1.0) * w
    g[:, c] = about(axis, solid._bell(need, 4.0) * FORWARD) @ g[:, c]


def placed(g, hips):
    """Where every pivot is, for the hips' places (n, 3) and the bones' turns."""
    at = np.zeros((len(g), len(clips.BONES), 3))
    at[:, 0] = hips
    for i, parent in enumerate(clips.PARENT):
        if parent >= 0:
            at[:, i] = at[:, parent] + turned(g[:, parent], PIVOT[i] - PIVOT[parent])
    return at


BALL = PIVOT[BONE["toe_l"]] - PIVOT[BONE["foot_l"]]
HEEL = np.array([-0.035 * 56, 0.0, -PIVOT[BONE["foot_l"]][2]])
SOLE = np.array([HEEL, [BALL[0], 0, -PIVOT[BONE["foot_l"]][2]]])  # under the ankle: heel and ball


UNDER = 0.025  # metres of his foot under the model's points of heel and toe


def grounded(body, g, size):
    """The hips' way, in the game's units, and the legs brought to feet that stand where his
    stand: the feet are put on the floor first, and hips and knees follow them.
    -> hips (n, 3), g, what is told (units)."""
    p = body.at.copy()
    p[..., 2] += UNDER - body.floor
    joints = (p[:, AT[23]] + p[:, AT[24]]) / 2 * size
    down = PIVOT[BONE["thigh_l"]] - PIVOT[0]
    hips = joints - turned(g[:, 0], down * Z)
    ankles, stood, off = [], [], []
    for k, s in enumerate("lr"):
        foot = g[:, BONE["foot_" + s]]
        soles = np.stack([turned(foot, v) for v in SOLE], 1)
        heel, ball = body.stands[:, 2 * k], body.stands[:, 2 * k + 1]
        his = np.stack([p[:, AT[29 + k]], p[:, AT[31 + k]]], 1) * size
        for part, on in ((0, heel), (1, ball)):  # (what stands is in one place)
            for a, b in runs(on):
                his[a:b, part, :2] = np.median(his[a:b, part, :2], axis=0)
        # Hung from the toe where that stands, from the heel where only that does, and from the
        # ankle where neither: smoothly from one to the other, and wholly while it stands.
        toe = _held(ball)
        back = _held(heel & ~ball) * (1 - toe)
        w = np.stack([back, toe, 1 - toe - back], 1)
        by = np.stack([his[:, 0] - soles[:, 0], his[:, 1] - soles[:, 1], p[:, AT[27 + k]] * size], 1)
        at = np.einsum("nk,nkd->nd", w, by)
        low = -soles[..., 2].min(1)  # an ankle's height with the sole on the floor
        lift = np.maximum(his[..., 2].min(1) - UNDER * size, 0) * w[:, 2]
        at[:, 2] = low + lift
        ankles.append(at)
        stood.append(heel | ball)
    # A leg reaches no further than it is long: the hips come down for it, smoothly.
    for turn in range(3):
        short = np.zeros(len(p))
        for k, s in enumerate("lr"):
            joint = hips + turned(g[:, 0], PIVOT[BONE["thigh_" + s]] - PIVOT[0])
            d = joint - ankles[k]
            most = 0.998 * LEG
            flat = np.minimum(np.hypot(d[:, 0], d[:, 1]), 0.99 * most)
            short = np.maximum(short, d[:, 2] - np.sqrt(most**2 - flat**2))
        hips[:, 2] -= _over(short)
    bent = []
    for k, s in enumerate("lr"):
        joint = hips + turned(g[:, 0], PIVOT[BONE["thigh_" + s]] - PIVOT[0])
        was = g[:, BONE["thigh_" + s]].copy()
        _leg(g, s, ankles[k] - joint)
        same = np.sum(was[..., 2] * g[:, BONE["thigh_" + s]][..., 2], -1)
        bent.append(np.degrees(np.arccos(np.clip(same, -1, 1))))
    return hips, g, {"stood": np.stack(stood, 1), "legs moved": np.stack(bent, 1)}


def runs(on):
    """The stretches (first, last + 1) in which it is so."""
    edge = np.flatnonzero(np.diff(np.concatenate([[0], np.asarray(on, int), [0]])))
    return list(zip(edge[::2], edge[1::2]))


def _held(on, far=6, wide=2.0):
    """1 where it is so, and smoothly to 0 before and after (`far` pictures and a bell of `wide`)."""
    near = np.max(np.stack([np.pad(on.astype(float), far)[i : i + len(on)] for i in range(2 * far + 1)]), 0)
    return np.maximum(solid._bell(near, wide), on)


def _over(a):
    """A smooth line that nowhere is under `a`."""
    a = np.maximum(a, 0)
    k = 8
    top = np.max(np.stack([np.pad(a, k, mode="edge")[i : i + len(a)] for i in range(2 * k + 1)]), 0)
    return np.maximum(solid._bell(top, 4.0), a)


def _leg(g, s, to):
    """Thigh and shin laid so that the ankle is `to` from the hip joint, the knee where it was."""
    thigh, shin = BONE["thigh_" + s], BONE["shin_" + s]
    a = PIVOT[thigh][2] - PIVOT[shin][2]
    b = PIVOT[shin][2] - PIVOT[BONE["foot_" + s]][2]
    long = np.clip(np.linalg.norm(to, axis=1), 0.3 * (a + b), 0.9995 * (a + b))
    u = unit(to)
    ahead = unit(across(g[:, thigh][..., 0], u))
    along = (a * a - b * b + long * long) / (2 * long)
    knee = along[:, None] * u + np.sqrt(np.maximum(a * a - along**2, 0))[:, None] * ahead
    ankle = long[:, None] * u
    side = np.cross(-u, ahead)  # (z up the leg, x ahead: y to the left)
    g[:, thigh] = frame(-knee, side, "zy")
    g[:, shin] = frame(knee - ankle, side, "zy")


def clip_of(body, stood, fps):
    """The clip: ([(21 quaternions, offset)], what is told, the pivots a frame of the film)."""
    head = float(np.median(facing(body.at)[stood]))
    r = about(Z, np.array(-head))
    turn = replace(body, at=body.at @ r.T)
    g, told = rotations(turn, stood)
    told["size"] = LEG / (body.lengths["thigh"] + body.lengths["shin"])
    if "both" in told:
        both_on(g, turn, told)
    if np.isfinite(body.pipe):
        told["cleared"] = cleared(g)
        if "both" in told and told["cleared"].max() > 0.05:  # (the left hand goes with it)
            at, w = placed(g, np.zeros((len(g), 3))), told["both"] * (told["cleared"] > 0.05)
            left, right = (g[:, BONE["hand_" + s]] for s in "lr")
            apart = told["hands"][1] - told["hands"][0]
            to = at[:, BONE["hand_r"]] + turned(right, apart * PROP - Y * PALM) - turned(left, Y * PALM)
            was = at[:, BONE["hand_l"]]
            _reach(g, at, "l", was + w[:, None] * (to - was), w > 0.01)
    hips, g, more = grounded(turn, g, told["size"])
    told.update(more, heading=head)
    start = np.median(hips[stood], axis=0) * [1, 1, 0]
    hips = hips - start
    at = placed(g, hips)
    pick = np.round(np.arange(0, len(g) - 1 + 1e-6, fps / FPS)).astype(int)
    q = np.zeros((len(pick), len(clips.BONES), 4))
    for i, parent in enumerate(clips.PARENT):
        m = g[pick, i]
        q[:, i] = quat(m if parent < 0 else np.swapaxes(g[pick, parent], 1, 2) @ m)
    off = (hips[pick] - PIVOT[0]) / HIPS_UP
    told.update(start=start, picked=pick)
    frames = [([tuple(map(float, x)) for x in q[k]], tuple(map(float, off[k]))) for k in range(len(pick))]
    return frames, told, at


def save(path, frames):
    if len(frames) > clips.MOST_FRAMES:
        long, most = len(frames) / FPS, clips.MOST_FRAMES // FPS
        raise solid.Refused(f"The movement is {long:.0f} s long, and a clip has at most {most}.")
    Path(path).write_bytes(clips.written(clips.packed(frames), FPS))


def read(path):
    """[(21 quaternions, offset)] of a clip's file, as gm-model's `unpack_quat` reads it."""
    raw = Path(path).read_bytes()
    n, body = int.from_bytes(raw[6:8], "little"), raw[12:]
    if raw[:4] != b"GMKC" or len(body) != n * clips.FRAME_BYTES:
        raise ValueError(f"{path} is no clip")
    words = np.frombuffer(body, "<u2").reshape(n, -1)
    out = []
    for w in words:
        rot = []
        for a, b, c in w[: 3 * len(clips.BONES)].reshape(-1, 3).astype(int):
            gone = (a >> 15) | ((b >> 15) << 1)
            three = [((v & 0x7FFF) - 16384) / (16383 * 2**0.5) for v in (a, b, c)]
            three.insert(gone, max(0.0, 1 - sum(v * v for v in three)) ** 0.5)
            rot.append(tuple(three))
        out.append((rot, tuple(w[3 * len(clips.BONES) :].astype(np.int16) / clips.OFFSET_ONE)))
    return raw[5], out
