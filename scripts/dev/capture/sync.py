"""The time between two films of one movement, from what both saw: how much the picture changes from
one frame to the next, in all and at four heights of it, and the sound where both have it. Seconds of the
clip (the phone's) are `s`, seconds of the second camera's film `c`; what is looked for is `c - s`.

One film has 120 pictures a second and the other 25 or 30. A pair of neighbouring pictures of the
slower one is laid over what the quicker one changed by IN THE SAME LENGTH OF TIME, so a dropped
picture, or another number of them a second, makes no difference; and as the quicker film's change
is known between its pictures too, the time comes out much finer than a picture of either.

Why the heights: two cameras that stand upright see a hand go up at the same moment, whichever side
of him they stand on, and how much of the picture changes they do not see alike. On drawn films from
five sides the heights brought the error from 23 ms to 5 in the worst of them (2027-01-01).

take.sh runs `time` (find it) and `show` (both films beside each other, show.py) in the image.
"""
import json
import sys
from pathlib import Path

import numpy as np

HOLE = 0.25  # seconds between two pictures from which on nothing is said about what lies between
COARSE, FINE = 0.004, 0.0005  # seconds a step
NEAR = 0.06  # seconds round the best place that are looked at finely
APART = 0.15  # seconds: a place further off than this from the best one is another place
BLOCK = 0.25  # seconds: what one resampling takes or leaves as a whole
AGAIN = 400  # resamplings
HEIGHTS = 4
SEEN = 0.6  # of the clip's movement must lie inside the second film
LIKE = 0.6  # the two movements' likeness (1: the same), at least; seen from behind him it is 0.55 to 0.75
RIVAL = 1.25  # so much worse must the second best place fit
UNSURE = 0.045  # seconds: surer than this, or it is not said
MOVES = 0.05  # grey levels a picture changes by, in all of it, where somebody moves
RATE = 8000  # of the sound
SOUND = 0.003  # seconds a clap is found to, at best
METRES = 0.010  # seconds the sound is under way longer to the one than to the other, at most (3 m)


class Unknown(Exception):
    """The time cannot be known: the words are for the man who filmed."""


def _rough(film):
    """(n, h, w) grey -> floats, two by two together: less noise, and a bar is wider than that."""
    n, h, w = film.shape
    f = film[:, : h // 2 * 2, : w // 2 * 2].reshape(n, h // 2, 2, w // 2, 2)
    return f.mean((2, 4), dtype=np.float32)


def _changes(a, b, floor=0.0):
    """(n, h): how much changed between each picture of `a` and that of `b`, row by row; `floor`:
    what noise does."""
    out = np.empty(a.shape[:2], np.float32)
    for i in range(0, len(a), 256):
        d = b[i : i + 256] - a[i : i + 256]
        d -= np.median(d[:, ::3, ::3], axis=(1, 2), keepdims=True)  # (a lamp's flicker, an exposure that moves)
        out[i : i + 256] = np.maximum(np.abs(d) - floor, 0).mean(2)
    return out


def _floor(rough):
    """Four times what the picture changes by where nothing moves."""
    some = np.linspace(0, len(rough) - 2, min(400, len(rough) - 1)).astype(int)
    still = np.sort(_changes(rough[some], rough[some + 1]).mean(1))[: max(3, len(some) // 10)]
    return max(2.0, 4 * 1.25 * float(np.median(still)))


class Heights:
    """The heights of a film's movement: where the lower and the upper end of it are, in rows."""

    def __init__(self, rows):
        share = rows.sum(0).cumsum() / max(1e-9, rows.sum())
        low, high = np.interp([0.03, 0.97], share, np.arange(len(share)))
        self.edges = np.linspace(low, high, HEIGHTS + 1) + 0.5
        self.edges[0], self.edges[-1] = 0, rows.shape[1]
        kept = self.cut(rows)
        self.top = np.maximum(np.percentile(kept, 98, axis=0), 1e-6)

    def cut(self, rows):
        """(n, h) -> (n, HEIGHTS + 1): each height's share, and all of it."""
        sums = np.concatenate([np.zeros((len(rows), 1)), rows.cumsum(1, dtype=float)], 1)
        k = np.floor(self.edges).astype(int).clip(0, rows.shape[1] - 1)
        part = self.edges - k
        at = sums[:, k] * (1 - part) + sums[:, k + 1] * part
        return np.c_[np.diff(at, axis=1), sums[:, -1]] / rows.shape[1]

    def even(self, kept):
        """A quick cut is ten times a slow lift: both shall count."""
        return np.log(kept / self.top + 0.05)


def _like(s):
    """(..., heights, 6) sums -> the correlation of all of them together."""
    n, x, y, xx, yy, xy = np.moveaxis(s, -1, 0)
    n = np.maximum(n, 1e-9)
    a, b = (xx - x * x / n).sum(-1), (yy - y * y / n).sum(-1)
    return (xy - x * y / n).sum(-1) / np.sqrt(np.maximum(a * b, 1e-12))


def _peak(t, v):
    """Where a curve is highest, between its steps too."""
    i = int(np.argmax(v))
    if 0 < i < len(v) - 1:
        a, b, c = v[i - 1 : i + 2]
        bend = a - 2 * b + c
        if bend < 0:
            return float(t[i] + 0.5 * (a - c) / bend * (t[1] - t[0]))
    return float(t[i])


class Movement:
    """Both films' changes, and how alike they are at any time between them."""

    def __init__(self, clip, clip_times, film, film_times):
        self.times, t = np.asarray(clip_times, float), np.asarray(film_times, float)
        self.clip, rough = _rough(clip), _rough(film)
        self.step = float(np.median(np.diff(self.times)))
        gap = np.diff(t)
        fine = (gap > 1e-4) & (gap < HOLE)
        if fine.sum() < 10:
            raise Unknown("The second camera's film is shorter than a movement.")
        rows = _changes(rough[:-1], rough[1:], _floor(rough))[fine]
        self.mid, self.gap = ((t[1:] + t[:-1]) / 2)[fine], gap[fine]
        self.film = Heights(rows)
        self.film_moves = float(self.film.top[-1])
        self.y = self.film.even(self.film.cut(rows))
        self.clip_floor, self.by = _floor(self.clip), {}
        usual = max(1, round(float(np.median(self.gap)) / self.step))
        rows = _changes(self.clip[:-usual], self.clip[usual:], self.clip_floor)
        self.heights = Heights(rows)
        self.whole = self.heights.cut(rows)[:, -1]  # (the clip's own movement, and when)
        self.whole_at = (self.times[:-usual] + self.times[usual:]) / 2
        self.moves = float(self.heights.top[-1])
        self.blocks = int((self.times[-1] - self.times[0]) / BLOCK) + 1

    def _over(self, k):
        if k not in self.by:
            kept = self.heights.cut(_changes(self.clip[:-k], self.clip[k:], self.clip_floor))
            self.by[k] = ((self.times[:-k] + self.times[k:]) / 2, kept)
        return self.by[k]

    def _clip_at(self, mid, gap):
        """What the clip changed by over `gap` round each of `mid`; outside of it NaN."""
        k = np.maximum(1, gap / self.step)
        low = np.maximum(1, np.floor(k + 1e-3).astype(int))
        out = np.full((len(mid), HEIGHTS + 1), np.nan)
        for n in np.unique(low):
            here = low == n
            one, two = (
                np.stack([np.interp(mid[here], t, v, left=np.nan, right=np.nan) for v in kept.T], 1)
                for t, kept in (self._over(n), self._over(n + 1))
            )
            part = np.clip(k[here] - n, 0, 1)[:, None]
            out[here] = one * (1 - part) + two * part
        return out

    def sums(self, shift, part=None):
        """(blocks, heights, 6) at one time between the films; `part`: seconds of the clip, from and to."""
        s = self.mid - shift
        inside = (s > self.times[0]) & (s < self.times[-1])
        if part is not None:
            inside &= (s >= part[0]) & (s < part[1])
        at = np.flatnonzero(inside)
        x = self._clip_at(s[at], self.gap[at])
        ok = np.isfinite(x[:, 0])
        x, y = self.heights.even(x[ok]), self.y[at[ok]]
        block = ((s[at[ok]] - self.times[0]) / BLOCK).astype(int)
        each = np.stack([np.ones_like(x), x, y, x * x, y * y, x * y], -1)
        out = np.zeros((self.blocks, *each.shape[1:]))
        np.add.at(out, block, each)
        return out

    def seen(self, shift):
        """The share of the clip's movement that the second film was there for."""
        s = self.mid - shift
        near = np.clip(np.searchsorted(s, self.whole_at), 1, len(s) - 1)
        off = np.minimum(np.abs(s[near] - self.whole_at), np.abs(s[near - 1] - self.whole_at))
        return float(self.whole[off < HOLE / 2].sum() / max(1e-9, self.whole.sum()))

    def again(self, seed=0):
        """(AGAIN, blocks): how often each resampling takes each stretch of the clip."""
        rng = np.random.default_rng(seed)
        return rng.multinomial(self.blocks, np.full(self.blocks, 1 / self.blocks), AGAIN).astype(float)

    def finely(self, near, part=None):
        """The time near one that is known roughly -> (seconds, 95 of 100 are nearer than, likeness)."""
        fine = np.arange(near - NEAR, near + NEAR, FINE)
        sums = np.stack([self.sums(s, part) for s in fine])
        curve = _like(sums.sum(1))
        shift = _peak(fine, curve)
        some = _like(np.einsum("ab,sbhk->ashk", self.again(), sums))
        off = [abs(_peak(fine, c) - shift) for c in some]
        return shift, max(0.002, float(np.percentile(off, 95))), float(curve.max())


def by_movement(m, low, high, hint=None):
    """-> {"shift", "sure", "like", "by"}. `hint`: where the clap says it is, (seconds, give or take): it
    chooses between two places that fit as well, and does nothing else."""
    if m.moves < MOVES:
        raise Unknown("Nothing moves in the clip: there is nothing to lay the two films together by.")
    if m.film_moves < MOVES:
        raise Unknown(
            "Nothing moves in the second camera's film in those seconds. Look at its picture (take.sh cam2 check): "
            "are you in it where you stand?"
        )
    shifts = np.arange(low, high + COARSE, COARSE)
    there = np.array([m.seen(s) for s in shifts[::10]]).repeat(10)[: len(shifts)] >= SEEN
    if not there.any():
        raise Unknown("The second camera's film does not reach over the clip's movement: most of it is missing there.")
    shifts = shifts[there]
    sums = np.stack([m.sums(s) for s in shifts])
    like = _like(sums.sum(1))
    peaks = [i for i in range(len(like)) if like[i] >= like[max(0, i - 1) : i + 2].max()]
    peaks.sort(key=lambda i: -like[i])
    best, by = peaks[0], "movement"
    if like[best] < LIKE:
        raise Unknown(
            f"What the two films saw does not match (likeness {max(0, like[best]):.2f} of 1, {LIKE} is needed). Either "
            "the second camera does not see you whole, or the phone's clock and this machine's are further apart than "
            "was looked for: with the phone on the cable here they are compared."
        )
    again = m.again()

    def as_good(j):
        a, b = (_like(np.einsum("ab,bhk->ahk", again, sums[i])) for i in (best, j))
        return (1 - like[j]) < RIVAL * (1 - like[best]) or np.mean(b >= a) > 0.02

    others = [i for i in peaks if abs(shifts[i] - shifts[best]) > APART][:4]
    close = [j for j in others if as_good(j)]
    if close:
        fits = [i for i in (best, *close) if hint and abs(shifts[i] - hint[0]) < hint[1]]
        if len(fits) != 1:
            raise Unknown(
                f"The movement fits at two places as well, {abs(shifts[close[0]] - shifts[best]):.2f} s apart: it "
                "repeats itself. One clap in sight of both cameras at the start tells them apart."
            )
        best, by = fits[0], "movement, and the clap to choose between two places that fit"
    shift, sure, like_ = m.finely(shifts[best])
    if sure > UNSURE:
        raise Unknown(
            f"The two movements are alike, but not sharp enough to say when: give or take {sure * 1000:.0f} ms, more than "
            "a picture of the second camera. A quick movement, or one clap in sight of both, gives the time."
        )
    return {"shift": shift, "sure": sure, "like": like_, "by": by}


def _onsets(pcm):
    """How suddenly the sound grows, a thousand times a second: a clap is a spike in it."""
    s = np.diff(np.asarray(pcm, np.float32), prepend=0)
    n = len(s) // (RATE // 1000)
    loud = np.log((s[: n * (RATE // 1000)].reshape(n, -1) ** 2).mean(1) + 1.0)
    grown = loud - np.convolve(np.pad(loud, (8, 0), mode="edge"), np.ones(8) / 8, "valid")[:-1][:n]
    return np.clip(grown - 1.5, 0, None)


def by_sound(clip, film, low, high):
    """The same from the sound of both, or None where no clap says it."""
    a, b = _onsets(clip), _onsets(film)
    if len(a) < 200 or len(b) < 200 or a.max() <= 0 or b.max() <= 0:
        return None
    size = 1 << int(np.ceil(np.log2(len(a) + len(b))))
    like = np.fft.irfft(np.fft.rfft(b, size) * np.conj(np.fft.rfft(a, size)), size)
    at = np.arange(int(np.floor(low * 1000)), int(np.ceil(high * 1000)) + 1)
    v = like[at % size]
    v = np.convolve(np.pad(v, 1, mode="edge"), [0.25, 0.5, 0.25], "valid")
    top = int(v.argmax())
    rest = v[np.abs(at - at[top]) > 30]
    if v[top] <= 0 or (len(rest) and v[top] < 1.6 * rest.max()):
        return None
    return {"shift": _peak(at / 1000, v), "sure": SOUND}


def drift(m, shift):
    """Do the two clocks part over the clip? The time found in its movement's first half alone and
    in its second alone -> {"ms", "sure", "over", "seen"}, or None where a half says too little. (Two
    clocks of this sort part by a thousandth of a second in 20: what is seen here is a fault.)"""
    share = m.whole.cumsum() / m.whole.sum()
    middle, one, two = np.interp([0.5, 0.25, 0.75], share, m.whole_at)
    halves = [m.finely(shift, part) for part in ((-np.inf, middle), (middle, np.inf))]
    if any(sure > UNSURE or like < LIKE for _, sure, like in halves):
        return None
    ms, sure = (halves[1][0] - halves[0][0]) * 1000, np.hypot(halves[0][1], halves[1][1]) * 1000
    return {"ms": float(ms), "sure": float(sure), "over": float(two - one), "seen": bool(abs(ms) > 2 * sure)}


def found(clip, film, low, high, sounds=None):
    """`clip` and `film`: (pictures, their seconds). -> the answer, or Unknown."""
    sound = by_sound(*sounds, low, high) if sounds else None
    m = Movement(*clip, *film)
    got = by_movement(m, low, high, hint=sound and (sound["shift"], APART / 2))
    got["sound"], got["drift"] = sound, drift(m, got["shift"])
    return got


def tell(got, had):
    """The answer in words. `had`: have the clip and the film a sound?"""
    sure = got["sure"] * 1000
    print(f"Second camera: in time to about {np.ceil(sure):.0f} ms, by the {got['by']} (the two movements are {got['like']:.2f} alike, 1 is the same).")
    if sure > 25:
        print("That is not sharp: look at the sheet before you trust it. A quick movement, or a clap in sight of both, makes it sharper.")
    if not all(had):
        print(f"By the sound: nothing, there is none in {'the phone clip' if not had[0] else 'the second camera film'}.")
    elif not got["sound"]:
        print("By the sound: nothing, no clap stands out in both.")
    else:
        off = (got["sound"]["shift"] - got["shift"]) * 1000
        if abs(off) <= sure + (SOUND + METRES) * 1000:
            print(f"The clap in the sound agrees, to {abs(off):.0f} ms.")
        else:
            print(
                f"The clap in the sound DISAGREES by {abs(off):.0f} ms. The movement was believed: sound needs 3 ms a metre, "
                "and many cameras send it beside their picture. Is the cut wrong in the sheet by that much, tell me."
            )
    d = got["drift"]
    if d and d["seen"]:
        print(f"The two clocks part: {d['ms']:+.0f} ms over {d['over']:.1f} s of the clip (give or take {d['sure']:.0f}).")
    elif d:
        print(f"The two clocks run alike as far as can be seen (within {max(abs(d['ms']), d['sure']):.0f} ms over {d['over']:.1f} s).")


def read(work, name, size):
    pictures = np.fromfile(f"{work}/{name}.raw", np.uint8).reshape(-1, size[1], size[0])
    times = np.array([float(t) for t in Path(work, f"{name}.times").read_text().split()])
    n = min(len(pictures), len(times))
    return pictures[:n], times[:n]


def main(do, work="/work"):
    if do == "show":
        import show

        films = show.Films(work)
        about = films.about
        m = np.load(f"{work}/moves.npz")
        at = show.moments(m["at"], m["moves"], about["from"], about["length"])
        import cv2

        cv2.imwrite(f"{work}/both.jpg", show.sheet(films, at), [cv2.IMWRITE_JPEG_QUALITY, 90])
        show.film(films, sys.stdout.buffer)
        return
    ask = json.loads(Path(work, "ask.json").read_text())
    clip, film = (read(work, name, ask["sizes"][name]) for name in ("clip", "film"))
    sounds = [np.fromfile(f"{work}/{n}.pcm", np.int16) for n in ("clip", "film")] if all(ask["sound"]) else None
    try:
        got = found(clip, film, ask["low"], ask["high"], sounds)
    except Unknown as no:
        print(f"Not put in time. {no}")
        sys.exit(3)
    rows = _changes(_rough(clip[0][:-4]), _rough(clip[0][4:]), 4.0)
    np.savez(f"{work}/moves.npz", at=(clip[1][:-4] + clip[1][4:]) / 2, moves=rows.mean(1))
    Path(work, "answer.json").write_text(json.dumps(got))
    tell(got, ask["sound"])


if __name__ == "__main__":
    main(sys.argv[1])
