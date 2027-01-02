"""The time between two films, on films that are drawn here: every shift is known."""
import io
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent)]
import cam2
import show
import swing
import sync

LONG = 6.0
PHONE = np.arange(0, LONG, 1 / 120)


def second(scene, fps, shift, seed, turn=90.0, before=0.9, after=0.9, lost=0.04):
    """Another camera's film of it: another size, place, tone and noise, some pictures lost; its first
    picture at any moment. -> (pictures, their seconds by its own clock)."""
    rng = np.random.default_rng(seed)
    t = np.arange(-before + rng.uniform(0, 1 / fps), LONG + after, 1 / fps)
    t = t[rng.random(len(t)) >= lost]
    film = scene.film(t, (320, 180), turn=turn, far=3.9, mid=(0.45, 0.55))
    return swing.worse(film, seed), np.round(t + shift, 3)  # (Matroska keeps thousandths)


class Shift(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.scenes = {s: swing.Swing(s, LONG) for s in (1, 2, 3, 4)}
        cls.clips = {s: (w.film(PHONE, (180, 320)), PHONE) for s, w in cls.scenes.items()}

    def find(self, seed, fps, shift, turn=90.0, **more):
        film = second(self.scenes[seed], fps, shift, seed, turn)
        return sync.found(self.clips[seed], film, shift - 1.9, shift + 2.3, **more)

    def test_found_to_four_thousandths(self):
        for fps in (25, 30):
            for seed, shift in ((1, 7.0), (2, 3.4567), (3, -0.7711), (4, 12.0183)):
                with self.subTest(fps=fps, seed=seed):
                    got = self.find(seed, fps, shift)
                    off = (got["shift"] - shift) * 1000
                    print(f"{fps} a second, shift {shift * 1000:9.1f} ms: off by {off:+.1f}, says {got['sure'] * 1000:.1f}", file=sys.stderr)
                    self.assertLess(abs(off), 4)
                    self.assertLess(abs(off), got["sure"] * 1000)

    def test_from_another_side_it_says_how_sure(self):
        for turn in (0.0, 45.0, 180.0, 270.0):
            with self.subTest(turn=turn):
                try:
                    got = self.find(2, 25, 5.4321, turn)
                except sync.Unknown as no:
                    self.assertIn("give or take", str(no))
                    continue
                off = (got["shift"] - 5.4321) * 1000
                print(f"the camera {turn:.0f} degrees round him: off by {off:+.1f} ms, says {got['sure'] * 1000:.1f}", file=sys.stderr)
                self.assertLess(abs(off), got["sure"] * 1000)

    def test_the_clap_agrees(self):
        shift = 2.3456
        sounds = (swing.sound(LONG, [0.9], seed=1), swing.sound(LONG + 4, [0.9 + shift], seed=2, hum=0.03))
        got = self.find(1, 25, shift, sounds=sounds)
        self.assertLess(abs(got["sound"]["shift"] - shift), 0.003)
        out = io.StringIO()
        with redirect_stdout(out):
            sync.tell(got, [True, True])
        self.assertIn("The clap in the sound agrees", out.getvalue())
        got["sound"]["shift"] += 0.12
        with redirect_stdout(out):
            sync.tell(got, [True, True])
        self.assertIn("DISAGREES by 1", out.getvalue())

    def test_a_clock_that_runs_off_is_seen(self):
        film, t = second(self.scenes[3], 30, 0.0, 3)
        m = sync.Movement(*self.clips[3], film, t)
        self.assertFalse(sync.drift(m, 0.0)["seen"])
        m = sync.Movement(*self.clips[3], film, t * 1.03)  # (30 ms a second: no clock is so bad)
        d = sync.drift(m, sync.by_movement(m, -1, 1)["shift"])
        self.assertTrue(d["seen"])
        self.assertAlmostEqual(d["ms"] / d["over"], 30, delta=8)


class Refusals(unittest.TestCase):
    def refused(self, words, clip, film, low=-2.0, high=2.0, **more):
        with self.assertRaises(sync.Unknown) as no:
            sync.found(clip, film, low, high, **more)
        self.assertIn(words, str(no.exception))

    def test_a_still_film(self):
        scene = swing.Swing(1, LONG)
        still = swing.worse(np.repeat(scene.film([0.0], (320, 180)), 150, 0), 1), np.arange(150) / 25
        moving = scene.film(PHONE, (180, 320)), PHONE
        quiet = swing.worse(np.repeat(scene.film([0.0], (180, 320)), 480, 0), 2, noise=2.0), np.arange(480) / 120
        self.refused("Nothing moves in the second camera's film", moving, still)
        self.refused("Nothing moves in the clip", quiet, still)

    def test_films_that_do_not_overlap(self):
        scene = swing.Swing(1, LONG)
        clip = scene.film(PHONE, (180, 320)), PHONE
        t = np.arange(4.9, 9, 1 / 25)
        self.refused("does not reach over", clip, (scene.film(t, (320, 180)), t), -0.5, 0.5)

    def test_a_movement_that_repeats_and_the_clap_that_helps(self):
        scene = swing.Swing(5, LONG, again=1.3)
        clip = scene.film(PHONE, (180, 320)), PHONE
        t = np.arange(-4, LONG + 4, 1 / 25)
        film = swing.worse(scene.film(t, (320, 180)), 1), t
        self.refused("repeats itself", clip, film)
        sounds = swing.sound(LONG, [2.0], seed=1), swing.sound(LONG + 4, [2.0], seed=2)
        got = sync.found(clip, film, -2, 2, sounds)
        self.assertLess(abs(got["shift"]), 0.004)
        self.assertIn("the clap to choose", got["by"])


class WhereATakeBegins(unittest.TestCase):
    def test_a_weapons_path_says_it_in_its_remarks(self):
        keys = "{ t = 0.50, at = [0] },   # 9.500 s of the clip\n{ t = 1.50, at = [0] },   # 10.250 s of the clip, haft filled in\n"
        text = "# from 20261228_210407.mp4, filmed\n%sformat = 1\nfps = 120\nframes = 240\nmoments = [0, 120, 180, 239]\nkeys = [\n" + keys + "]\n"
        with tempfile.TemporaryDirectory() as d:
            file = Path(d, "take.toml")
            file.write_text(text % "")
            self.assertEqual(cam2.span(Path(d)), ("20261228_210407.mp4", 9.0, 2.0))
            file.write_text(text % "# Its first picture is second 9.0070 of the clip.\n")
            self.assertEqual(cam2.span(Path(d)), ("20261228_210407.mp4", 9.007, 2.0))


class Shown(unittest.TestCase):
    def test_the_six_moments(self):
        t = np.arange(0, 6, 1 / 120)
        e = 0.02 + 1.0 * np.exp(-(((t - 2.0) / 0.3) ** 2)) + 6.0 * np.exp(-(((t - 3.0) / 0.1) ** 2)) + np.exp(-(((t - 4.0) / 0.3) ** 2))
        first, _, wound, cut, through, end = show.moments(t, e, 1.0, 4.5)
        self.assertAlmostEqual(cut, 2.0, delta=0.03)  # (seconds of the take)
        self.assertTrue(0.4 < first < 1.0 < wound < 1.9 and cut < through < 2.4 < end)


if __name__ == "__main__":
    unittest.main()
