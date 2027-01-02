"""Where in a clip a movement is: he stands still, moves, and stands as he stood before.

Read from two small things of the whole clip: every frame at 180 x 320 in grey (how much of the
picture changes), and four pictures a second (whether a whole man is in it, and how he stands).
Nothing is followed here: that is done in the pieces this finds, and only there.
"""
import numpy as np

import body

STILL = 1.7  # per cent of the picture that changes in 50 ms, at most, while he stands still
STANDS = 0.4  # seconds he is still for, at least, before a movement
RESTS = 0.25  # and after it
BLOW = 4.0  # per cent that changes at the most of a movement; less is a sway
LONGEST = 5.0  # seconds a movement lasts at most
BEFORE, AFTER = 0.35, 0.15  # seconds kept round it for the fit, which cuts it exactly


class Refused(Exception):
    """The clip cannot be read: the words are for the man who filmed it."""


def motion(small, fps):
    """Per cent of the picture that changes round each frame (n, h, w: grey)."""
    n, h, w = small.shape
    gap = max(1, round(0.05 * fps))
    if n <= 4 * gap:
        raise Refused("The clip is shorter than a movement.")
    rough = small[:, : h // 4 * 4, : w // 4 * 4].reshape(n, h // 4, 4, w // 4, 4)
    rough = rough.mean((2, 4), dtype=np.float32)
    step = np.abs(rough[gap:] - rough[:-gap])
    step -= np.median(step, axis=(1, 2), keepdims=True)  # (the lamp's own flicker)
    share = (step > 6).mean((1, 2)) * 100
    share = np.pad(share, (gap // 2, n - len(share) - gap // 2), mode="edge")
    wide = max(1, round(0.1 * fps)) | 1
    return np.convolve(np.pad(share, wide // 2, mode="edge"), np.ones(wide) / wide, "valid")


def runs(true, least):
    """The stretches (first, last + 1) of at least `least` frames in which `true` holds."""
    edge = np.diff(np.concatenate([[0], true.astype(int), [0]]))
    pairs = zip(np.flatnonzero(edge == 1), np.flatnonzero(edge == -1))
    return [(int(a), int(b)) for a, b in pairs if b - a >= least]


def whole(man, tall):
    """A whole man: his shoulders, hips and ankles are in the picture."""
    p = man[list(body.SHOULDERS + body.HIPS + body.ANKLES)]
    if np.isnan(p[:, 0]).any() or p[:, 1].max() > tall or p[:4, 2].min() < 0.5:
        return False
    return p[4:, 1].mean() - p[:2, 1].mean() > 0.2 * tall


def _torso(man):
    s, h = man[list(body.SHOULDERS), :2].mean(0), man[list(body.HIPS), :2].mean(0)
    return np.hypot(*(s - h))


def as_before(man, was, tall):
    """He stands as he stood: the shoulders and the hands are where they were, nearly."""
    if not whole(man, tall):
        return False
    long = _torso(was)
    for pair, far in ((body.SHOULDERS, 0.45), (body.WRISTS, 0.8)):
        d = man[list(pair), :2].mean(0) - was[list(pair), :2].mean(0)
        if np.hypot(*d) > far * long:
            return False
    return True


def walked_off(man, was, tall):
    """His feet are not where he struck from, or not in the picture any more."""
    feet = man[list(body.ANKLES), :2]
    if np.isnan(feet).any() or feet[:, 1].max() > tall:
        return True
    return np.hypot(*(feet.mean(0) - was[list(body.ANKLES), :2].mean(0))) > 0.5 * _torso(was)


def leaves(men, at, begin, end, tall, fps):
    """The frame from which he goes to the phone (or out of the picture) in a movement, or None where
    he does not: at its end he is not whole in the picture, or near; and he set out for it when his
    feet were last where he had stood."""
    inside = [(int(f), man) for f, man in zip(at, men) if begin - 0.3 * fps <= f <= end]
    if len(inside) < 2 or not whole(inside[0][1], tall):
        return None
    was, last = inside[0][1], inside[-1][1]
    if whole(last, tall) and _torso(last) < 1.35 * _torso(was):
        return None
    home = lambda man: whole(man, tall) and _far_off(man, was) < 0.35 * _torso(was)
    return max(f for f, man in inside if man is was or home(man))


def _far_off(man, was):
    feet = [m[list(body.ANKLES), :2].mean(0) for m in (man, was)]
    return np.hypot(*(feet[0] - feet[1]))


def movements(share, men, at, fps, tall, steps=False):
    """[(first, last, ended still)] in frames, with the margins. `men`: the bodies in the few
    pictures (k, 33, 6); `at`: their frames; `tall`: those pictures' height. `steps`: a movement
    may end in another place and pose than it began in, wherever he is still next."""
    still = share < STILL
    man_at = lambda f: men[int(np.abs(at - f).argmin())]
    stands = [r for r in runs(still, STANDS * fps) if whole(man_at((r[0] + r[1]) / 2), tall)]
    if not stands:
        raise Refused(
            "He never stands still in this clip: a movement needs a second of stillness before "
            "it, with the whole man in the picture."
        )
    out, free = [], 0
    for first, begin in stands:
        if begin < free or begin >= len(share) - 0.3 * fps:
            continue
        was = man_at(max(first, begin - 0.2 * fps))
        end, rested = min(len(share) - 1, int(begin + LONGEST * fps)), False
        for a, b in runs(still, RESTS * fps):
            if a > begin + 0.3 * fps and a < end and (steps or as_before(man_at((a + b) / 2), was, tall)):
                end, rested = a, True
                break
        for f, man, then in zip(at, men, men[1:]):  # (twice running: one reading may be wrong)
            gone = walked_off(man, was, tall) and walked_off(then, was, tall)
            if begin + 0.5 * fps < f < end and gone and not steps:
                end, rested = int(f), False
                break
        if share[begin:end].max() < BLOW:
            continue
        cut = max(0, begin - round(BEFORE * fps)), min(len(share) - 1, end + round(AFTER * fps))
        out.append((*cut, rested))
        free = end
    if not out:
        raise Refused("He stands still in this clip, and there is no movement after it.")
    return out


def empty_room(pictures, men):
    """The room without him: the middle of the pictures nobody is in. None: he is in all."""
    bare = [p for p, m in zip(pictures, men) if np.isnan(m[0, 0])]
    return np.median(np.stack(bare[-12:]), axis=0).astype(np.uint8) if bare else None
