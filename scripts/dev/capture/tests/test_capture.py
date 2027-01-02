"""take.sh's reader on drawn pictures: `take.sh test`. No phone, no footage, no body model."""
import argparse
import contextlib
import io
import json
import os
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path
from unittest import mock

import cv2
import numpy as np

sys.path[:0] = [os.path.dirname(os.path.dirname(os.path.abspath(__file__))), os.path.dirname(__file__)]
import body  # noqa: E402
import cut  # noqa: E402
import drawn  # noqa: E402
import fit  # noqa: E402
import marks  # noqa: E402
import read  # noqa: E402
import table  # noqa: E402

GRIPS = Path(os.environ.get("GRIPS", "/grips.toml")).read_text()
ROWS = tomllib.loads(GRIPS)["blow"]


def ends(men, ways, longs):
    """The marks where they are drawn: the tip and the butt of every frame."""
    fist = men[:, 16, :2]
    way = ways / np.hypot(*ways.T)[:, None] * longs[:, None]
    return fist + way * (1 - drawn.GRIP - 0.065), fist - way * (drawn.GRIP - 0.055)


def turned(a, b):
    return np.abs((np.asarray(a) - b + 180) % 360 - 180)


class Moments(unittest.TestCase):
    def test_the_four_moments_come_from_the_tip(self):
        men, ways, longs = drawn.movement()
        f = fit.fit(men, *ends(men, ways, longs), drawn.FPS, ROWS["overhead"], "overhead", "side", 1)
        for got, true in zip(f.moments, drawn.TIMES):
            self.assertAlmostEqual(got / drawn.FPS, true, delta=0.07)
        self.assertEqual(f.moments, sorted(set(f.moments)))
        self.assertLess(f.off_wall, 10)

    def test_a_hidden_mark_is_filled_and_counted(self):
        men, ways, longs = drawn.movement()
        tip, butt = ends(men, ways, longs)
        true = fit.haft(men, tip, butt, drawn.FPS)[0]
        gone = slice(70, 75)
        tip[gone] = butt[gone] = np.nan
        f = fit.fit(men, tip, butt, drawn.FPS, ROWS["overhead"], "overhead", "side", 1)
        self.assertEqual((f.filled, f.from_hand), (5, 0))
        self.assertLess(turned(fit.haft(men, tip, butt, drawn.FPS)[0], true).max(), 6)
        # Hidden for long: the hand and the tip say where the haft points.
        tip, butt = ends(men, ways, longs)
        butt[60:90] = np.nan
        f = fit.fit(men, tip, butt, drawn.FPS, ROWS["overhead"], "overhead", "side", 1)
        self.assertEqual((f.filled, f.from_hand), (0, 30))
        self.assertLess(turned(fit.haft(men, tip, butt, drawn.FPS)[0], true).max(), 2)

    def test_a_slow_pipe_is_no_blow(self):
        men, ways, longs = drawn.movement()
        n = len(men)
        slow = np.linspace(35, 60, n)
        ways = np.stack([np.cos(np.radians(slow)), -np.sin(np.radians(slow))], 1)
        men = np.repeat(men[:1], n, 0)
        with self.assertRaisesRegex(cut.Refused, "not fast enough for a blow"):
            fit.fit(men, *ends(men, ways, longs), 120, ROWS["overhead"], "overhead", "side", 1)

    def test_the_pipe_turned_about_at_the_hip_is_no_blow(self):
        men, ways, longs = drawn.movement()
        still = np.repeat(men[:1], len(men), 0)
        tip, butt = ends(still, ways, longs)  # as fast as the blow, and the hands stay
        for blow in ("overhead", "slam"):
            with self.assertRaisesRegex(cut.Refused, "His hands stayed in one spot while the pipe turned"):
                fit.fit(still, tip, butt, drawn.FPS, ROWS[blow], blow, "side", 1)
        # The blow of the game whose hands go least, the sweep's, is well over it; so is this one.
        keys = [k["at"][::2] for k in ROWS["sweep"]["keys"] if 1 <= k["t"] <= 2]
        least = max(np.hypot(*np.subtract(a, b)) for a in keys for b in keys)
        self.assertGreater(least, 1.5 * fit.LEAST_TRAVEL)
        f = fit.fit(men, *ends(men, ways, longs), drawn.FPS, ROWS["overhead"], "overhead", "side", 1)
        self.assertGreater(f.travel, 3 * fit.LEAST_TRAVEL)

    def test_a_slam_lands_at_its_moment_one(self):
        men, ways, longs = drawn.movement()
        f = fit.fit(men, *ends(men, ways, longs), drawn.FPS, ROWS["slam"], "slam", "side", 1)
        self.assertAlmostEqual(f.moments[1] / drawn.FPS, drawn.TIMES[2], delta=0.07)
        self.assertEqual([k["t"] for k in f.keys], [k["t"] for k in ROWS["slam"]["keys"]])


class Row(unittest.TestCase):
    def check(self, view, right):
        men, ways, longs = drawn.movement(view, right)
        row = ROWS["overhead"]
        f = fit.fit(men, *ends(men, ways, longs), drawn.FPS, row, "overhead", view, right)
        seen, unseen = (0, 1) if view == "side" else (1, 0)
        self.assertEqual([k["t"] for k in f.keys], list(fit.KEYS))
        for k, own in zip(f.keys, row["keys"]):
            fist, angle = drawn.path(k["frame"] / drawn.FPS)
            got = np.degrees(np.arctan2(k["to"][2], k["to"][seen]))
            self.assertLess(turned(got, angle), 6, k)
            np.testing.assert_allclose(k["at"][[seen, 2]], fist / 220, atol=0.06)
            self.assertAlmostEqual(k["at"][unseen], own["at"][unseen])
            self.assertAlmostEqual(k["to"][unseen], (own["to"] / np.linalg.norm(own["to"]))[unseen], 5)
            self.assertAlmostEqual(np.linalg.norm(k["to"]), 1)
            self.assertAlmostEqual(np.dot(k["to"], k["edge"]), 0)
            self.assertEqual(k["turn"], own["turn"])
            if view == "front":
                self.assertEqual(k["lean"], own["lean"])
            else:
                self.assertAlmostEqual(k["lean"], 0, delta=1)
        # The edge leads the cut: in its middle it goes where the tip goes.
        mid = f.keys[3]
        now, then = (np.radians(drawn.path((mid["frame"] + d) / drawn.FPS)[1]) for d in (0, 1))
        goes = np.array([np.cos(then) - np.cos(now), np.sin(then) - np.sin(now)])
        self.assertGreater(np.dot(goes, mid["edge"][[seen, 2]]), 0)

    def test_from_his_right_side(self):
        self.check("side", 1)

    def test_from_his_left_side(self):
        self.check("side", -1)

    def test_from_the_front(self):
        self.check("front", 1)


class Marks(unittest.TestCase):
    def test_a_dark_tip_and_a_blue_cloth(self):
        self.check(marks.YELLOW)

    def test_a_blue_butt(self):
        self.check(marks.BLUE)

    def check(self, colour):
        men, ways, longs = drawn.movement()
        bare = drawn.room()
        with tempfile.TemporaryDirectory() as d:
            files = []
            for i, (m, w, n) in enumerate(zip(men, ways, longs)):
                files.append(f"{d}/{i:04d}.png")
                shade = 0.45 if 90 < i < 120 else 1.0  # his own shadow
                img = drawn.draw(bare, m, m[16, :2], w, n, shade, 130 <= i < 134, colour == marks.BLUE)
                cv2.imwrite(files[-1], img)
            hands = men[:, 16, :2]
            found = marks.read(files, bare, hands, 280)
            long, butt_is = marks.length_of(found[:30], hands, 280)
            tip, butt = marks.follow(found, hands, long * 1.15, butt_is)
        self.assertEqual(butt_is, colour)
        self.assertAlmostEqual(long, drawn.PIPE * 0.88, delta=8)
        self.assertGreater(np.isfinite(tip[:, 0]).mean(), 0.93)
        self.assertGreater(np.isfinite(butt[:, 0]).mean(), 0.9)
        self.assertTrue(np.isfinite(tip[91:120, 0]).mean() > 0.9, "the dark tip is lost")
        true = np.degrees(np.arctan2(-ways[:, 1], ways[:, 0]))
        angle, _, _ = fit.haft(men, tip, butt, drawn.FPS)
        self.assertLess(np.percentile(turned(angle, true), 95), 5)


def small(at):
    """The clip in small: he is a dark bar at `at` (x, a hand's height), None: not there."""
    f = np.full((320, 180), 200, np.uint8)
    if at is not None:
        x, y = int(at[0]), int(at[1])
        f[100:260, x : x + 24] = 25
        f[y : y + 50, x : x + 70] = 60
    return f


class Cutting(unittest.TestCase):
    def clip(self, *parts):
        """parts: (seconds, x from, x to, sways of the hand); None as x: nobody there."""
        frames, men = [], []
        for secs, a, b, blows in parts:
            n = round(secs * 120)
            for i in range(n):
                s = i / n
                if a is None:
                    frames.append(small(None))
                    men.append(np.full((33, 6), np.nan))
                    continue
                x = a + (b - a) * s
                y = 170 - 110 * np.sin(np.pi * s) * blows
                frames.append(small((x, y)))
                m = drawn.man(np.array([3 * x + 100.0, 3 * y]), np.array([3 * x + 30.0, 330.0]))
                men.append(m)
        at = np.arange(0, len(frames), 30)
        share = cut.motion(np.stack(frames), 120)
        return cut.movements(share, np.stack(men)[at], at, 120, 960), len(frames)

    def test_two_movements_and_no_walk(self):
        found, _ = self.clip(
            (0.6, None, None, 0), (1, 0, 80, 0), (1, 80, 80, 0), (1.2, 80, 80, 1),
            (1, 80, 80, 0), (0.8, 80, 80, 1), (1, 80, 80, 0), (1, 80, 0, 0),
        )  # fmt: skip
        self.assertEqual(len(found), 2)
        for (a, b, rested), (begin, end) in zip(found, ((2.6, 3.8), (4.8, 5.6))):
            self.assertTrue(rested)
            self.assertAlmostEqual(a / 120, begin - cut.BEFORE, delta=0.12)
            self.assertAlmostEqual(b / 120, end + cut.AFTER, delta=0.12)

    def test_one_who_walks_off_at_once(self):
        found, n = self.clip((1, 80, 80, 0), (1.2, 80, 80, 1), (1.2, 80, 0, 0))
        self.assertEqual(len(found), 1)
        self.assertFalse(found[0][2])
        self.assertLess(found[0][1], n - 50)

    def test_the_refusals(self):
        with self.assertRaisesRegex(cut.Refused, "never stands still"):
            self.clip((3, 0, 120, 1))
        with self.assertRaisesRegex(cut.Refused, "no movement after it"):
            self.clip((2, 80, 80, 0))
        with self.assertRaisesRegex(cut.Refused, "shorter than a movement"):
            self.clip((0.1, 80, 80, 0))


class Take(unittest.TestCase):
    """The whole of `fit`, but for the body model."""

    def run_fit(self, yaw=0.0, force=False, bare_pipe=False, skill=None, more=False):
        men, ways, longs = drawn.movement(yaw=yaw)
        bare = drawn.room()
        with tempfile.TemporaryDirectory() as d:
            os.makedirs(f"{d}/takes")
            cv2.imwrite(f"{d}/room.png", bare)
            for i, (m, w, n) in enumerate(zip(men, ways, longs)):
                img = bare if bare_pipe else drawn.draw(bare, m, m[16, :2], w, n)
                cv2.imwrite(f"{d}/cut00-{i + 1:04d}.jpg", img, [cv2.IMWRITE_JPEG_QUALITY, 95])
            Path(d, "grips.toml").write_text(GRIPS)
            clip = {"empty": True, "from": [5.0], "rested": [True]}
            still = np.repeat(men[:1], len(men), 0)
            if more:  # a second movement: the pipe turned about in hands that stay
                clip = {"empty": True, "from": [5.0, 9.0], "rested": [True, True]}
                for i, (m, w, n) in enumerate(zip(still, ways, longs)):
                    cv2.imwrite(f"{d}/cut01-{i + 1:04d}.jpg", drawn.draw(bare, m, m[16, :2], w, n))
            Path(d, "clip.json").write_text(json.dumps(clip))
            find = lambda files, fps=0: still if "cut01" in files[0] else men
            a = argparse.Namespace(
                work=d, takes=f"{d}/takes", takes_name="T", grips=f"{d}/grips.toml", fps=120, blow="overhead",
                view=None, weapon="greataxe", skill=skill, name='A "test"', date="20261228-160302", clip="c.mp4", force=force,
            )  # fmt: skip
            said, code = io.StringIO(), 0
            with mock.patch.object(body, "find", find), contextlib.redirect_stdout(said):
                try:
                    read.do_fit(a)
                except SystemExit as end:
                    code = end.code
            made = sorted(os.listdir(f"{d}/takes"))
            text = Path(d, "takes", made[0], "take.toml").read_text() if made else ""
            files = os.listdir(f"{d}/takes/{made[0]}/frames") if made else []
        return said.getvalue(), code, made, text, files

    def test_a_take_is_written(self):
        said, code, made, text, files = self.run_fit()
        self.assertEqual((code, made), (0, ["overhead-20261228-160302"]), said)
        take = tomllib.loads(text)
        self.assertEqual((take["format"], take["like"], take["faces"]), (1, "overhead", "right"))
        self.assertEqual((take["name"], take["show"], take["fps"]), ('A "test"', "greataxe", 120))
        self.assertEqual(len(files), take["frames"])
        self.assertEqual((take["moments"][0], take["moments"][3]), (0, take["frames"] - 1))
        self.assertEqual(len(take["blow"]["keys"]), 6)
        self.assertIn("outward, the turn and the hand's slide are the game's own row's", text)
        self.assertIn("View: side (guessed", said)
        self.assertLessEqual(len(said.splitlines()), 11)
        # And into the bench's table: that blow's keys, nothing else.
        shipped = GRIPS
        filmed = table.replaced(shipped, text)
        self.assertEqual(tomllib.loads(filmed)["blow"]["overhead"]["keys"], take["blow"]["keys"])
        self.assertEqual(tomllib.loads(filmed)["blow"]["slam"], ROWS["slam"])
        self.assertTrue(table.untouched(filmed))
        self.assertFalse(table.untouched(filmed + "\n"))
        self.assertFalse(table.untouched(shipped))

    def test_a_skill_s_take(self):
        _, code, made, text, _ = self.run_fit(skill="parry")
        self.assertEqual((code, made), (0, ["greataxe_parry-20261228-160302"]))
        take = tomllib.loads(text)
        self.assertEqual((take["weapon"], take["skill"], take["like"]), ("greataxe", "parry", "overhead"))
        self.assertNotIn("skill", tomllib.loads(self.run_fit()[3]))

    def test_the_handling_after_a_blow_is_said(self):
        said, code, made, _, _ = self.run_fit(more=True)
        self.assertEqual((code, made), (0, ["overhead-20261228-160302"]), said)
        self.assertIn("Movement 2 (9.3 s) is no take: His hands stayed in one spot", said)

    def test_three_quarters_is_refused(self):
        said, code, made, _, _ = self.run_fit(yaw=50)
        self.assertEqual((code, made), (3, []))
        self.assertRegex(said, "He stood about (4|5)[0-9] degrees off .read from his pipe.")
        self.assertIn("side-on to the phone", said)
        self.assertEqual(self.run_fit(yaw=50, force=True)[1], 0)

    def test_no_marks(self):
        said, code, made, _, _ = self.run_fit(bare_pipe=True)
        self.assertEqual((code, made), (3, []))
        self.assertIn("No blue tip and yellow or blue butt by his hands", said)


if __name__ == "__main__":
    unittest.main()
