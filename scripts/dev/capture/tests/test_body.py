"""take.sh body on a made-up man: his points are the game's own T-pose, turned by hand. No footage."""
import os
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import numpy as np

sys.path[:0] = [os.path.dirname(os.path.dirname(os.path.abspath(__file__))), os.path.dirname(__file__)]
import bones  # noqa: E402
import cut  # noqa: E402
import filmed  # noqa: E402
import haft  # noqa: E402
import solid  # noqa: E402

METRE = 33.0  # the game's units a metre of him
FPS = 120
SIZE = (540, 960)



def man(n, arm=None, turn=None, knee=None):
    """(n, 33, 3) metres, the feet on the floor, facing the room's x. `arm`: the left arm raised
    from the T-pose, `turn`: all of him about the upright, `knee`: the right shin bent back,
    radians a frame."""
    zero = np.zeros(n)
    arm, turn, knee = (zero if a is None else np.asarray(a, float) for a in (arm, turn, knee))
    p = {name: np.tile(bones.PIVOT[i], (n, 1)) for name, i in bones.BONE.items()}
    lift = lambda at, joint: joint + bones.turned(bones.about(bones.X, arm), at - joint)
    fold = lambda at, joint: joint + bones.turned(bones.about(bones.Y, knee), at - joint)
    m = np.zeros((n, 33, 3))
    head = p["head"] + [0, 0, 3.0]
    m[:, 0], m[:, 7], m[:, 8] = head + [4, 0, 0], head + [0, 2, 0], head + [0, -2, 0]
    for k, s in enumerate("lr"):
        out = bones.Y * (1 - 2 * k)
        m[:, 11 + k], m[:, 13 + k], m[:, 15 + k] = p["upper_arm_" + s], p["forearm_" + s], p["hand_" + s]
        m[:, 17 + k] = p["hand_" + s] + 3 * out - [1.2, 0, 0]
        m[:, 19 + k] = p["hand_" + s] + 3 * out + [1.2, 0, 0]
        m[:, 23 + k], m[:, 25 + k], m[:, 27 + k] = p["thigh_" + s], p["shin_" + s], p["foot_" + s]
        m[:, 29 + k] = p["foot_" + s] * [1, 1, 0] + [-2, 0, 0.825]
        m[:, 31 + k] = p["foot_" + s] * [1, 1, 0] + [5, 0, 0.825]
    for k in (13, 15, 17, 19):
        m[:, k] = lift(m[:, k], p["upper_arm_l"])
    for k in (28, 30, 32):
        m[:, k] = fold(m[:, k], p["shin_r"])
    return bones.turned(bones.about(bones.Z, turn)[:, None], m) / METRE


def solved(m, **more):
    """The man as `solid` hands him on."""
    n = len(m)
    at = np.full((n, solid.POINTS, 3), np.nan)
    at[:, : len(solid.KEPT)] = m[:, solid.KEPT]
    lengths = {"thigh": 0.225 * 56 / METRE, "shin": 0.225 * 56 / METRE}
    stands = np.ones((n, 4), bool)
    for k, v in more.get("lifted", {}).items():
        stands[:, k] = v
    camera = solid.Camera(0.7 * SIZE[1], (SIZE[0] / 2, SIZE[1] / 2), 0.0)
    return solid.Body(at, camera, 0.825 / METRE, lengths, stands, m, np.zeros((n, solid.POINTS)),
                      float("nan"), np.zeros((n, 2), bool))


def angle(q):
    return np.degrees(2 * np.arccos(np.clip(abs(q[3]), 0, 1)))


def clip(m, **more):
    stood = np.arange(len(m)) < 40
    frames, told, at = bones.clip_of(solved(m, **more), stood, FPS)
    return frames, told, at


def bone(frames, k, name):
    return np.array(frames[k][0][bones.BONE[name]])


class Turns(unittest.TestCase):
    """From points to rotations."""

    def test_a_t_pose_gives_no_rotation(self):
        frames, _, _ = clip(man(80))
        self.assertEqual(len(frames), 20)
        for name in bones.BONE:
            # (A leg is never quite straight: a knee at its very end would snap.)
            self.assertLess(angle(bone(frames, 10, name)), 8 if name[:4] in ("thig", "shin", "foot") else 1.5, name)
        np.testing.assert_allclose(frames[10][1], 0, atol=0.01)

    def test_an_arm_raised_a_quarter_turn_is_that(self):
        up = np.pi / 2 * np.clip((np.arange(160) - 60) / 60, 0, 1)
        frames, _, _ = clip(man(160, arm=up))
        q = bone(frames, -1, "upper_arm_l")
        self.assertAlmostEqual(angle(q), 90, delta=2)
        np.testing.assert_allclose(bones.unit(q[:3]) * np.sign(q[3]), bones.X, atol=0.03)
        for name in ("forearm_l", "upper_arm_r", "hips", "chest"):
            self.assertLess(angle(bone(frames, -1, name)), 2, name)

    def test_a_body_turned_about_turns_the_hips_alone(self):
        way = np.pi * np.clip((np.arange(200) - 60) / 100, 0, 1)
        apart = np.abs(np.arange(200) - 110) > 60
        frames, told, _ = clip(man(200, turn=way + 0.7), lifted={k: apart & (np.arange(200) < 110) for k in range(4)})
        self.assertAlmostEqual(told["heading"], 0.7, delta=0.02)
        self.assertLess(angle(bone(frames, 5, "hips")), 1.5)
        q = bone(frames, -1, "hips")
        self.assertAlmostEqual(angle(q), 180, delta=2)
        self.assertGreater(abs(q[2]), 0.99)
        for name in ("chest", "thigh_l", "upper_arm_r"):
            self.assertLess(angle(bone(frames, -1, name)), 5, name)

    def test_a_bent_knee_folds_back_and_only_there(self):
        fold = 1.2 * np.clip((np.arange(160) - 60) / 60, 0, 1)
        frames, _, _ = clip(man(160, knee=fold), lifted={2: np.arange(160) < 60, 3: np.arange(160) < 60})
        q = bone(frames, -1, "shin_r")
        self.assertAlmostEqual(angle(q), np.degrees(1.2), delta=6)
        self.assertGreater(q[1] * np.sign(q[3]), 0.3)  # about y, the foot to the back
        self.assertLess(angle(bone(frames, -1, "shin_l")), 8)

    def test_the_file_reads_back(self):
        way = np.linspace(0, 5, 160)
        frames, _, _ = clip(man(160, arm=np.sin(way), turn=np.where(np.arange(160) < 45, 0, way)))
        with tempfile.TemporaryDirectory() as d:
            bones.save(f"{d}/clip.gmk", frames)
            raw = Path(d, "clip.gmk").read_bytes()
            fps, back = bones.read(f"{d}/clip.gmk")
        self.assertEqual(raw[:4] + raw[4:6], b"GMKC\x01\x1e")
        self.assertEqual((fps, len(back)), (30, len(frames)))
        for (q, o), (r, p) in zip(frames, back):
            np.testing.assert_allclose(np.abs(np.sum(np.array(q) * np.array(r), axis=1)), 1, atol=1e-7)
            np.testing.assert_allclose(o, p, atol=1e-4)

    def test_a_movement_too_long_for_a_clip_is_refused(self):
        with self.assertRaisesRegex(cut.Refused, "at most 20"):
            bones.save("/tmp/none.gmk", [None] * 601)

    def test_a_standing_foot_stays_where_it_is(self):
        """The hips sway; the feet are read a little wrong each frame."""
        m = man(200)
        sway = 0.05 * np.sin(np.arange(200) / 25) * (np.arange(200) > 45)
        for k in (0, 7, 8, *range(11, 27)):
            m[:, k, 1] += sway
        rng = np.random.default_rng(3)
        m[:, 27:33, :2] += solid._bell(rng.normal(0, 0.01, (200, 6, 2)), 3)
        _, told, at = clip(m)
        most, _ = filmed.slide(at, solved(m), told["size"])
        self.assertLess(most, 0.8)
        for s in "lr":
            low = at[:, bones.BONE["toe_" + s], 2] - bones.PIVOT[bones.BONE["toe_" + s]][2]
            self.assertLess(np.abs(low).max(), 0.6)


class Pipe(unittest.TestCase):
    def test_a_blade_in_his_hand_lies_along_the_pipe(self):
        haft_way = bones.unit(np.array([[0.3, 0.8, 0.5], [0.9, -0.1, -0.3]]))
        hand = bones._holding(haft_way, np.array([[0.0, -1, 0]] * 2), np.array([[0.0, -1, 0]] * 2))
        np.testing.assert_allclose(bones.turned(hand, bones.PROP), haft_way, atol=1e-6)

    def test_the_way_round_is_found_past_wrong_blots(self):
        """A pipe turned once round before him: which side of the picture's plane it is on comes from the way it
        goes, and a blot of his shirt while it is hidden does not take it."""
        n = 120
        cam = solid.Camera(0.7 * SIZE[1], (SIZE[0] / 2, SIZE[1] / 2), 0.0)
        turn = np.linspace(0, 2 * np.pi, n)
        way = np.stack([np.cos(turn), -np.sin(turn), np.full(n, 0.1)], 1)
        way = bones.unit(way)
        spine = np.tile([[0, 2.5, -0.3], [0, 2.5, 0.2], [0, 2.5, 0.4]], (n, 1, 1)).astype(float)
        fist = np.tile([-0.1, 2.0, 0.0], (n, 1))  # well before him: he is no hindrance
        side = np.tile([0.4, 0.0, 0.0], (n, 1))
        tip, butt = cam.seen(fist + 0.64 * way)[0], cam.seen(fist - 0.16 * way)[0]
        shirt = (*cam.seen(np.array([0.1, 2.4, 0.1]))[0], 300, 0.06)
        found = []
        for i in range(n):
            hidden = 70 < i < 80
            found.append(([shirt] if hidden else [shirt, (*tip[i], 200, 0.22)], [(*butt[i], 90, 0.1)]))
        got, px = haft.directions(found, (0, 1), (0.22, 0.1), fist, np.ones(n), way, spine, side, cam, 0.8, 0.2, FPS)
        off = np.degrees(np.arccos(np.clip(np.sum(got * way, 1), -1, 1)))
        self.assertLess(np.percentile(off, 95), 18)
        self.assertLess(np.median(off), 8)
        self.assertLess(np.abs(px[60, 0] - tip[60]).max(), 1e-6)


class BothHands(unittest.TestCase):
    """A weapon of two hands: when the left one is on it, and that the game's body has it there."""

    def setUp(self):
        n = 240
        self.cam = solid.Camera(0.7 * SIZE[1], (SIZE[0] / 2, SIZE[1] / 2), 0.0)
        ahead = np.array([1.0, 0, 0.2]) / np.hypot(1, 0.2)
        butt = np.tile([-0.3, 2.4, 0.0], (n, 1))
        self.ends = np.stack([butt + 0.9 * ahead, butt], 1)
        t = np.arange(n)
        free = np.clip(np.abs(t - 120) - 60, 0, 40)[:, None] / 40 * [0, 0, -0.35]  # on it from 60 to 180
        left = butt + 0.08 * ahead + free
        self.men = np.ones((n, 33, 6))
        for k in (15, 17, 19):
            self.men[:, k, :2] = self.cam.seen(left)[0]

    def on(self):
        return solid.second_of(self.men, self.ends, self.cam, FPS)

    def test_the_left_hand_is_seen_to_come_and_go(self):
        on, share = self.on()
        self.assertAlmostEqual(share * 0.9, 0.08, delta=0.01)
        first, last = np.flatnonzero(on)[[0, -1]]
        self.assertTrue(48 < first < 64 and 176 < last < 194, (first, last))
        self.assertTrue(on[first:last].all())

    def test_a_hidden_hand_holds_on(self):
        self.men[90:150, 15, 2] = 0.1  # hidden through the cut, and guessed far off
        self.men[90:150, 15:20, :2] += 200
        on, _ = self.on()
        self.assertTrue(on[64:176].all())

    def test_a_hand_that_is_never_near_is_not_on_it(self):
        self.men[:, 15:20, :2] += 200
        self.assertIsNone(self.on())

    def test_the_game_s_left_hand_is_on_the_weapon(self):
        """His right hand is before the left on a pipe across him; the rig is broader than he is."""
        n = 60
        m = man(n)
        way = bones.unit(np.array([0.2, 0.9, 0.3]))
        right = np.array([0.45, -0.05, 1.15])
        for k, at in ((16, right), (15, right - 0.17 * way)):
            for j in (k, k + 2, k + 4):
                m[:, j] = at
        b = solved(m)
        b.at[:, solid.TIP], b.at[:, solid.BUTT] = right + 0.6 * way, right - 0.25 * way
        b.pipe, b.hands, b.both = 0.85, (0.25, 0.08), np.arange(n) >= 30
        frames, told, _ = bones.clip_of(b, np.arange(n) < 20, FPS)
        size = told["size"]
        for k, both in ((2, False), (14, True)):
            turns = {name: np.eye(3) for name in bones.BONE}
            for name, parent in zip(bones.clips.BONES, bones.clips.PARENT):
                x, y, z, w = frames[k][0][bones.BONE[name]]
                own = bones.about(bones.unit(np.array([x, y, z]) + 1e-12), np.array(2 * np.arctan2(np.hypot(np.hypot(x, y), z), w)))
                turns[name] = own if parent < 0 else turns[bones.clips.BONES[parent]] @ own
            g = np.stack([turns[name] for name in bones.clips.BONES])[None]
            at = bones.placed(g, np.zeros((1, 3)))[0]
            palm = lambda s, out: at[bones.BONE["hand_" + s]] + turns["hand_" + s] @ (out * bones.Y * bones.PALM)
            apart = palm("l", 1) - palm("r", -1)
            along = turns["hand_r"] @ bones.PROP
            off = np.linalg.norm(apart - apart @ along * along)
            if both:
                self.assertLess(off, 0.1)
                self.assertAlmostEqual(float(apart @ along), -0.17 * size, delta=0.1)
        self.assertAlmostEqual(told["hands"][0], 0.25 * size, delta=1e-6)


class Moved(unittest.TestCase):
    """A movement is judged by the body."""

    def body(self, far):
        at = np.zeros((200, solid.POINTS, 3))
        at[:, solid.AT[16], 2] = far * np.clip((np.arange(200) - 60) / 60, 0, 1)
        return at, np.arange(200) < 50

    def test_where_it_begins_and_ends(self):
        first, last = filmed.moved(*self.body(0.8), FPS)
        self.assertTrue(38 < first < 62 and 118 < last < 160, (first, last))

    def test_a_pipe_turned_in_a_still_hand_is_none(self):
        with self.assertRaisesRegex(cut.Refused, "You hardly moved in it: your right hand went farthest, 6 cm"):
            filmed.moved(*self.body(0.06), FPS)

    def test_the_way_to_the_phone_is_left_out(self):
        def men(size, x=100):
            m = np.ones((33, 6))
            m[:, :2] = x, 300
            m[[11, 12], 1], m[[23, 24], 1], m[27:33, 1] = 300, 300 + 60 * size, 300 + 220 * size
            return m

        at = np.arange(0, 300, 30)
        walks = [men(1)] * 2 + [men(1.0 + 0.2 * k, 100 + 15 * k) for k in range(8)]
        gone = cut.leaves(walks, at, 30, 280, 960, FPS)
        self.assertTrue(30 <= gone <= 90, gone)
        self.assertIsNone(cut.leaves([men(1)] * 5 + [men(1, 160)] * 5, at, 30, 280, 960, FPS), "a step aside is a movement")


def pictured(m, away=2.4, down=0.25):
    """A man of the room as `body` gives him: (n, 33, 6), seen by a camera that looks down."""
    cam = solid.Camera(solid.FOCAL * SIZE[1], (SIZE[0] / 2, SIZE[1] / 2), down)
    at = m + [0, away, -1.4]
    px, _ = cam.seen(at)
    hips = (m[:, 23] + m[:, 24]) / 2
    own = (m - hips[:, None]) @ cam.axes().T
    return np.concatenate([px, np.ones((*px.shape[:2], 1)), own], axis=2), at


class Solve(unittest.TestCase):
    def setUp(self):
        n = 150
        t = np.clip((np.arange(n) - 50) / 80, 0, 1)
        # (He faces the camera, lets the arm down, and raises it while he turns away.)
        self.men, self.true = pictured(man(n, arm=-1.3 + 1.5 * t, turn=-np.pi / 2 + 1.0 * t))
        self.stood = np.arange(n) < 48

    def test_the_band_is_solved_exactly(self):
        rng = np.random.default_rng(1)
        for n in (7, 8):
            d = 3
            a = rng.normal(size=(n, d, d))
            diag = a @ np.swapaxes(a, 1, 2) + 12 * np.eye(d)
            near, far = rng.normal(size=(2, n, d))
            near[-1] = far[-1] = far[-2] = 0
            whole = np.zeros((n * d, n * d))
            for i in range(n):
                whole[i * d : i * d + d, i * d : i * d + d] = diag[i]
                for step, m in ((1, near), (2, far)):
                    if i + step < n:
                        k, j = np.arange(d) + i * d, np.arange(d) + (i + step) * d
                        whole[k, j] = whole[j, k] = m[i]
            rhs = rng.normal(size=(n, d))
            np.testing.assert_allclose(solid._band(diag, near, far, rhs).ravel(), np.linalg.solve(whole, rhs.ravel()), atol=1e-9)

    def limb(self, b, a, c):
        return np.linalg.norm(b.at[:, solid.AT[a]] - b.at[:, solid.AT[c]], axis=1)

    def test_a_wrong_depth_is_put_right_by_the_bones_length(self):
        men = self.men.copy()
        men[70:110, 13:21, 5] *= 0.3  # the arms' depth of the model, squeezed as it is in a swing
        raw = np.linalg.norm(men[:, 11, 3:] - men[:, 13, 3:], axis=1)
        b = solid.solve(men, self.stood, FPS, SIZE)
        long = 0.155 * 56 / METRE
        self.assertGreater(np.ptp(raw), 0.03)
        self.assertLess(np.abs(self.limb(b, 11, 13) - long).max(), 0.02)
        self.assertAlmostEqual(np.degrees(b.camera.down), np.degrees(0.25), delta=1.5)

    def test_a_limb_that_is_not_seen_is_carried(self):
        men = self.men.copy()
        men[80:92, [13, 15, 17, 19], 2] = 0.05
        men[80:92, [13, 15, 17, 19], :2] += 90  # a guess, and a wrong one
        men[80:92, [13, 15, 17, 19], 3:] = 0
        b = solid.solve(men, self.stood, FPS, SIZE)
        whole = solid.solve(self.men, self.stood, FPS, SIZE)
        off = np.linalg.norm(b.at[80:92, solid.AT[15]] - whole.at[80:92, solid.AT[15]], axis=1)
        self.assertLess(off.max(), 0.08)
        self.assertEqual(filmed.carried(men)["left arm"], 12)

    def test_the_smoothing_has_no_lag(self):
        b = solid.solve(self.men, self.stood, FPS, SIZE)
        now, was = (np.linalg.norm(np.gradient(a, axis=0), axis=1) for a in (b.at[:, solid.AT[15]], self.true[:, 15]))
        slip = [np.sum(now[12:-12] * was[12 + k : len(was) - 12 + k]) for k in range(-10, 11)]
        self.assertLessEqual(abs(int(np.argmax(slip)) - 10), 1)

    def test_who_does_not_stand_still_first_is_refused(self):
        self.assertGreater(filmed.stands_still(self.men, FPS)[:48].mean(), 0.7)
        self.assertFalse(filmed.stands_still(self.men, FPS)[70:].any())
        men, _ = pictured(man(150, turn=np.arange(150) / 20))
        with self.assertRaisesRegex(cut.Refused, "does not stand still"):
            filmed.stands_still(men, FPS)


class Whole(unittest.TestCase):
    def test_a_folder_is_made_with_a_clip_and_its_numbers(self):
        import argparse

        import cv2

        n = 150
        men, _ = pictured(man(n, arm=-1.3 + 1.2 * np.clip((np.arange(n) - 50) / 80, 0, 1), turn=np.full(n, -np.pi / 2)))
        with tempfile.TemporaryDirectory() as d:
            os.mkdir(f"{d}/out")
            cv2.imwrite(f"{d}/room.png", np.full((SIZE[1], SIZE[0], 3), 200, np.uint8))
            a = argparse.Namespace(work=d, fps=FPS, takes=f"{d}/out", takes_name="there", name="sword_x, 1 Jan", clip="a.mp4",
                                   weapon="sword", skill="x", grips=f"{d}/grips.toml")
            Path(d, "grips.toml").write_text("[prop.sword]\nradius = 1.0\n")
            for i in range(n):
                cv2.imwrite(f"{d}/cut00-{i + 1:04d}.jpg", np.full((16, 9, 3), i, np.uint8))
            with mock.patch.object(filmed.body, "find", lambda files, fps: men), \
                 mock.patch.object(filmed, "pipe_in", lambda *_: None), mock.patch("builtins.print") as told:
                filmed.one(a, 0, 3.5, f"{d}/out/sword_x-1")
            self.assertEqual(sorted(os.listdir(f"{d}/out")), ["sword_x-1"])
            made = Path(d, "out/sword_x-1")
            self.assertEqual(sorted(os.listdir(made)), ["body.npz", "clip.gmk", "frames", "take.toml"])
            import tomllib

            row = tomllib.loads((made / "take.toml").read_text())
            self.assertEqual((row["format"], row["name"], row["show"], row["skill"]), (2, "sword_x, 1 Jan", "sword", "x"))
            self.assertEqual((row["film"]["from"], row["film"]["pipe"]), (3.5, 0))
            self.assertNotIn("both", row)
            # The film and the clip begin together and are as long as each other.
            fps, frames = bones.read(made / row["body"])
            self.assertEqual(len(os.listdir(made / "frames")), row["frames"])
            self.assertAlmostEqual((row["frames"] - 1) / row["fps"], (len(frames) - 1) / fps, delta=1 / 30)
            self.assertAlmostEqual(row["faces"], 0, delta=3)
            self.assertTrue(0 < row["start"] < row["end"] < (len(frames) - 1) / fps + 0.02)
            words = " ".join(str(c.args[0]) for c in told.call_args_list)
            self.assertIn("No pipe was found", words)
            self.assertIn("Take: there/sword_x-1", words)


if __name__ == "__main__":
    unittest.main()
