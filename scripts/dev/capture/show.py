"""The two films of a take beside each other, for the eye: one sheet of six moments, and a film at a
quarter of the speed. The phone's picture that is shown is the one nearest in time to the second
camera's, so what differs in the two is the time between the films and not the pictures' own step.
"""
import glob
import json
from pathlib import Path

import cv2
import numpy as np

SLOW = 4
OUT = 30  # pictures a second of the film
PAPER, INK, SOFT, SAME = (28, 28, 28), (240, 240, 240), (170, 170, 170), (120, 220, 120)
NAMES = ("the first move", "the wind-up", "the wind-up's end", "the cut", "the cut's end", "the end")


def moments(times, e, from_, length):
    """Six seconds of the take. `e`: how much the clip changes at `times` (its own seconds). (Not the
    moments a take of a weapon's path has: one of his has them in the wind-up.)"""
    own = (times >= from_) & (times <= from_ + length)
    t, e = times[own] - from_, e[own]
    if len(t) < 20:
        return list(np.linspace(0, length, 6))
    wide = max(1, round(0.05 / np.median(np.diff(t)))) | 1
    e = np.convolve(np.pad(e, wide // 2, mode="edge"), np.ones(wide) / wide, "valid")
    top = int(e.argmax())
    moved = np.flatnonzero(e > 0.12 * e[top])
    first, last = int(moved[0]), int(moved[-1])
    back = max(first, int(np.searchsorted(t, t[top] - 0.7)))
    wound = back + int(e[back : top + 1].argmin())
    through = np.flatnonzero(e[top:] < 0.35 * e[top])
    through = top + int(through[0]) if len(through) else last
    return [float(t[i]) for i in (first, (first + wound) // 2, wound, top, through, max(last, through))]


class Films:
    def __init__(self, work):
        self.about = json.loads(Path(work, "show.json").read_text())
        self.files, self.times = {}, {}
        for name in ("clip", "film"):
            self.files[name] = sorted(glob.glob(f"{work}/show-{name}-*.jpg"))
            times = np.array([float(t) for t in Path(work, f"show-{name}.times").read_text().split()])
            n = min(len(times), len(self.files[name]))
            self.files[name], self.times[name] = self.files[name][:n], times[:n]
        self.last = {}

    def near(self, name, t):
        return int(np.abs(self.times[name] - t).argmin())

    def picture(self, name, k, tall):
        if self.last.get(name, (None,))[0] != (k, tall):
            p = cv2.imread(self.files[name][k])
            self.last[name] = (k, tall), cv2.resize(p, (round(p.shape[1] * tall / p.shape[0]), tall), interpolation=cv2.INTER_AREA)
        return self.last[name][1]

    def pair(self, k, j, tall, head=""):
        """The k-th picture of the clip and the j-th of the second camera, with the time on each."""
        a, b = self.picture("clip", k, tall), self.picture("film", j, tall)
        s, c = (self.times[n][i] + self.about["from"] for n, i in (("clip", k), ("film", j)))
        gap = 8
        img = np.full((tall + 56, a.shape[1] + gap + b.shape[1], 3), PAPER, np.uint8)
        img[56:, : a.shape[1]], img[56:, a.shape[1] + gap :] = a, b
        off = (c - s) * 1000
        same = abs(off) <= 5
        word = "the same moment" if same else f"{abs(off):.0f} ms {'later' if off > 0 else 'earlier'}"

        def say(x, y, text, ink=INK, big=0.55):
            cv2.putText(img, text, (x, y), cv2.FONT_HERSHEY_SIMPLEX, big, ink, 1, cv2.LINE_AA)

        say(6, 22, head)
        say(6, 46, f"phone {s:.3f} s")
        say(a.shape[1] + gap + 6, 46, f"second camera {c:.3f} s of the phone's clip: {word}", SAME if same else SOFT)
        return img


def even(img):
    return img[: img.shape[0] // 2 * 2, : img.shape[1] // 2 * 2]


def sheet(films, at):
    """Six moments, two beside each other, each at a picture of the second camera."""
    pairs = []
    for name, t in zip(NAMES, at):
        j = films.near("film", t)
        k = films.near("clip", films.times["film"][j])
        pairs.append(films.pair(k, j, 540, name))
    gap = np.full((pairs[0].shape[0], 16, 3), PAPER, np.uint8)
    img = np.vstack([np.hstack([pairs[i], gap, pairs[i + 1]]) for i in (0, 2, 4)])
    foot = np.full((40, img.shape[1], 3), PAPER, np.uint8)
    words = f"In time to about {films.about['sure'] * 1000:.0f} ms. At the cut the weapon must be at the same place in both."
    cv2.putText(foot, words, (6, 26), cv2.FONT_HERSHEY_SIMPLEX, 0.6, INK, 1, cv2.LINE_AA)
    return np.vstack([img, foot])


def film(films, out):
    """Every picture of it to `out`, as JPEG after JPEG."""
    for n in range(int(films.about["length"] * OUT * SLOW)):
        t = n / OUT / SLOW
        img = films.pair(films.near("clip", t), films.near("film", t), 720, f"a quarter of the speed, {t:.2f} s of the take")
        out.write(cv2.imencode(".jpg", even(img), [cv2.IMWRITE_JPEG_QUALITY, 90])[1].tobytes())
