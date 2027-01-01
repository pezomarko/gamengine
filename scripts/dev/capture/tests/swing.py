"""A drawn man who swings a drawn bar in a room, seen by as many cameras as are asked for: for the
tests of sync.py. Every moment is a formula, so a film of it can begin at any fraction of a second
and the time between two films is known exactly. No footage of anybody."""
import cv2
import numpy as np


class Swing:
    """`seed`: another man's other movement. `length` in seconds; he stands still, claps, swings
    `blows` times, and stands again. `again`: seconds after which all of it repeats exactly."""

    def __init__(self, seed=1, length=8.0, blows=2, again=None):
        rng = np.random.default_rng(seed)
        self.length, self.again = length, again
        room = 2.2 if again is None else 0.1
        free = (length - room - 0.4) / blows if again is None else again / blows
        self.keys = []  # (second, the bar's angle up, its angle out, the crouch)
        self.keys.append((0, -60.0, 0.0, 0.0))
        for k in range(blows):
            a = room + k * free
            up, cut, back = a + rng.uniform(0.3, 0.45) * free, 0, a + 0.95 * free
            cut = up + rng.uniform(0.18, 0.3)
            self.keys += [(a, -60.0, 0.0, 0.0), (up, rng.uniform(90, 150), rng.uniform(-50, 50), 0.05)]
            self.keys += [(cut, rng.uniform(-75, -40), rng.uniform(-60, 60), 0.18), (back, -60.0, 0.0, 0.0)]
        self.clap = 0.9 if again is None else None

    def pose(self, t):
        if self.again:
            t = t % self.again
        keys = np.array(self.keys)
        k = int(np.clip(np.searchsorted(keys[:, 0], t, "right") - 1, 0, len(keys) - 1))
        if k == len(keys) - 1:
            return keys[-1, 1:]
        a, b = keys[k], keys[k + 1]
        x = np.clip((t - a[0]) / max(1e-6, b[0] - a[0]), 0, 1)
        return a[1:] + (b[1:] - a[1:]) * x * x * (3 - 2 * x)

    def lines(self, t):
        """Lines in space (metres: x ahead of him, y to his left, z up), each with its width."""
        up, out, low = self.pose(t)
        up, out = np.radians(up), np.radians(out)
        hip, neck = np.array([-0.3 * low, 0, 0.95 - low]), np.array([0.8 * low, 0, 1.45 - low])
        ahead = np.array([np.cos(up) * np.cos(out), np.cos(up) * np.sin(out), np.sin(up)])
        fist = neck + 0.5 * ahead + np.array([0.08, 0, -0.1])
        lines = [(hip, neck, 0.3, 90), (neck + [0, 0, 0.12], neck + [0, 0, 0.22], 0.18, 150)]
        for side in (0.17, -0.17):
            knee = np.array([0.5 * low, side, 0.48 - low / 3])
            lines += [(hip + [0, side / 2, 0], knee, 0.15, 60), (knee, np.array([0, side, 0.05]), 0.11, 50)]
            away = 0.0
            if self.clap is not None and side > 0:  # (the left hand alone: the other holds the bar)
                away = 0.35 * np.clip(1 - abs(t - self.clap) / 0.18, 0, 1)
            lines.append((neck + [0, side, 0], fist + [0, side * away * 4, away], 0.09, 140))
        lines.append((fist - 0.1 * ahead, fist + 0.75 * ahead, 0.045, 235))
        return lines

    def seen(self, t, size, turn=90.0, far=3.2, mid=(0.5, 0.52)):
        """The picture, grey. `turn`: degrees round him the camera stands, 90 at his left side."""
        wide, tall = size
        a = np.radians(turn)
        to_him = -np.array([np.cos(a), np.sin(a), 0])
        right = np.array([to_him[1], -to_him[0], 0])
        focal = 0.9 * tall if tall > wide else 1.1 * tall
        img = np.full((tall, wide), 175, np.uint8)
        img[int(tall * 0.8) :] = 110
        cv2.rectangle(img, (int(wide * 0.1), int(tall * 0.5)), (int(wide * 0.2), int(tall * 0.8)), 60, -1)

        def put(p):
            deep = far + p @ to_him
            return (mid[0] * wide + focal * (p @ right) / deep, mid[1] * tall - focal * (p[2] - 1.05) / deep), deep

        for p, q, thick, grey in sorted(self.lines(t), key=lambda l: -((l[0] + l[1]) / 2 @ to_him)):
            (a_, da), (b_, db) = put(np.asarray(p, float)), put(np.asarray(q, float))
            px = max(1, round(focal * thick / ((da + db) / 2)))
            cv2.line(img, *(tuple(round(v * 16) for v in e) for e in (a_, b_)), grey, px, cv2.LINE_AA, 4)
        return img

    def film(self, times, size, **view):
        return np.stack([self.seen(t, size, **view) for t in times])


def worse(film, seed=0, gain=0.7, lift=25, noise=3.0, quality=40):
    """The film as a cheaper camera has it: its tones off, noise, and squeezed hard."""
    rng = np.random.default_rng(seed)
    out = []
    for p in film:
        p = np.clip(p * gain + lift + rng.normal(0, noise, p.shape), 0, 255).astype(np.uint8)
        out.append(cv2.imdecode(cv2.imencode(".jpg", p, [cv2.IMWRITE_JPEG_QUALITY, quality])[1], 0))
    return np.stack(out)


def sound(length, claps, rate=8000, seed=0, hum=0.01, late=0.0):
    """A quiet room with a click at each of `claps`."""
    rng = np.random.default_rng(seed)
    t = np.arange(int(length * rate)) / rate
    s = rng.normal(0, hum, len(t))
    for c in claps:
        x = t - c - late
        s += np.where(x >= 0, 0.8 * np.exp(-np.clip(x, 0, 9) / 0.012), 0) * np.sin(2 * np.pi * 1400 * x)
    return (np.clip(s, -1, 1) * 32767).astype(np.int16)


def films(folder):
    """For live.py: clip.raw, the phone's 120 a second from LATER on, and film.raw, 25 a second."""
    scene = Swing(6, LIVE, blows=5)
    for name, times, size, more in (
        ("clip", LATER + np.arange(0, CLIP, 1 / 120), (180, 320), {}),
        ("film", np.arange(0, LIVE, 1 / 25), (640, 360), {"far": 3.9, "turn": 75.0}),
    ):
        with open(f"{folder}/{name}.raw", "wb") as out:
            for p in scene.film(times, size, **more):
                out.write((p if name == "clip" else np.clip(p * 0.75 + 20, 0, 255).astype(np.uint8)).tobytes())


LIVE, LATER, CLIP = 16.0, 4.3217, 8.0  # seconds: the film, where in it the phone's clip begins, its length

if __name__ == "__main__":
    import sys

    films(sys.argv[1])
