"""The tray's steps (tray/taking.py) with stand-ins for adb, ssh, rsync and the import: no phone, no
PC, no window. `take.sh test` runs it; so does `python3 -m unittest` here (GRIPS names grips.toml)."""
import fcntl
import os
import sys
import tempfile
import threading
import time
import tomllib
import unittest
from pathlib import Path
from unittest import mock

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "tray"))
import taking  # noqa: E402

GRIPS = Path(os.environ.get("GRIPS", "/grips.toml"))
ROW = ("Overhead for the Greataxe", "overhead", "greataxe")

# Each writes its call down. What it plays is a file in the test's folder ($W).
STANDS = {
    "adb": """
at=here; [ -n "$DEV" ] && at=dev
echo "adb $at $*" >>"$W/calls"
[ "$1" = -s ] && shift 2
case "$1 $2" in
  "devices "*) echo "List of devices attached"; [ -f "$W/phone-$at" ] && printf 'RF1\\t%s\\n' "$(cat "$W/phone-$at")"; exit 0 ;;
  "shell ls"*) [ -f "$W/no-clip" ] || printf '/sdcard/DCIM/Camera/20270102_030405.mp4\\r\\n/sdcard/DCIM/Camera/20260101_000000.mp4\\r\\n' ;;
  "pull "*) [ -f "$W/pull-fails" ] && exit 1; echo film >"$3" ;;
esac
""",
    "ssh": """
while [ "$1" = -o ]; do shift 2; done
echo "ssh $1" >>"$W/calls"
[ -f "$W/ssh-down" ] && { echo "ssh: connect to host: No route" >&2; exit 255; }
[ -f "$W/ssh-hangs" ] && exec sleep 30
shift
DEV=1 exec sh -c "$*"
""",
    "rsync": """
while [ "${1#-}" != "$1" ]; do [ "$1" = -e ] && shift; shift; done
echo "rsync $1 $2" >>"$W/calls"
[ -f "$W/rsync-cut" ] && { mkdir -p "$2/frames"; echo half >"$2/frames/0001.jpg"; echo "connection unexpectedly closed"; exit 12; }
mkdir -p "${2#*:}"
cp -r "${1#*:}"$(case "$1" in */) echo . ;; esac) "${2#*:}"
""",
    "take.sh": """
echo "take.sh $ANDROID_SERIAL $*" >>"$W/calls"
[ -f "$W/import-slow" ] && sleep 1.5
[ -f "$W/import-hangs" ] && exec sleep 30
[ -f "$W/import-says" ] && { cat "$W/import-says"; exit 3; }
for t in $(cat "$W/made"); do
  mkdir -p "$GM_CAPTURE_DIR/takes/$t/frames"; echo x >"$GM_CAPTURE_DIR/takes/$t/frames/0001.jpg"
  printf 'format = 1\\nname = "Overhead, filmed"\\nlike = "overhead"\\n' >"$GM_CAPTURE_DIR/takes/$t/take.toml"
  echo "Marks found: tip 100%, butt 93%. Haft filled in between in 16 frames."
  echo "View: side (guessed). He stood about 36 degrees off, by his pipe (over 38 is refused)."
  echo "Take: $GM_CAPTURE_DIR/takes/$t"
done
""",
}


class Kinds(unittest.TestCase):
    def test_the_shipped_list_is_the_game_s(self):
        grips = tomllib.loads(GRIPS.read_text())
        text = (HERE.parent / "tray/blows.txt").read_text()
        good, wrong = taking.kinds(text, (set(grips["blow"]), set(grips["prop"])))
        self.assertEqual(wrong, [])
        self.assertEqual([g[1:] for g in good], [
            ("overhead", "greataxe"), ("overhead", "warhammer"), ("sweep", "greatsword"),
            ("thrust", "spear"), ("slam", "warhammer"),
        ])

    def test_wrong_rows_are_said_and_the_others_kept(self):
        text = "# a word\n\nA | slam | maul\nB | kick | maul\nC | slam | spoon\nD | slam\n a | slam | maul\nE | $(x) | maul\n" + "F" * 41 + " | slam | maul"
        good, wrong = taking.kinds(text, ({"slam"}, {"maul"}))
        self.assertEqual(good, [("A", "slam", "maul")])
        for line, words in zip(wrong, ["Line 4: the game has no movement “kick”", "Line 5: the game has no weapon “spoon”",
                                       "Line 6: it needs three parts", "Line 7: “a” is there already",
                                       "Line 8: the game has no movement", "Line 9: the name is longer"], strict=True):
            self.assertIn(words, line)
        self.assertEqual(len(taking.kinds("E | $(x) | maul")[1]), 1, "no table to ask: a shell's word is still none")


class Names(unittest.TestCase):
    def test_a_name_he_has_gets_a_number(self):
        name = lambda taken: taking.a_new_name("Slam", "slam-20261228-182021b", taken)
        self.assertEqual(name(set()), "Slam, 28 Dec 18:20")
        self.assertEqual(name({"slam, 28 dec 18:20"}), "Slam, 28 Dec 18:20, no. 2")
        self.assertEqual(name({"slam, 28 dec 18:20", "slam, 28 dec 18:20, no. 2"}), "Slam, 28 Dec 18:20, no. 3")


class Matters(unittest.TestCase):
    def test_the_line_of_a_report(self):
        stood = "View: side (as told). He stood about 36 degrees off, by his pipe (over 38 is refused)."
        self.assertEqual(taking.what_matters([stood, "Note: no stillness after it."]),
                         "You stood about 36 degrees off (over 38 is refused); no stillness after it.")
        lost = "Movement 2 (9.0 s) is no take: He is not found."
        self.assertEqual(taking.what_matters([stood, lost]), lost)
        self.assertEqual(taking.what_matters([]), "")


class Steps(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        w = self.w = Path(self.tmp.name)
        for d in ("bin", "bench/takes", "dev/clips", "dev/takes", "tray"):
            (w / d).mkdir(parents=True)
        for name, body in STANDS.items():
            (w / "bin" / name).write_text("#!/bin/sh\n" + body)
            (w / "bin" / name).chmod(0o755)
        self.put("made", "overhead-20270102-030405")
        env = mock.patch.dict(os.environ, {"PATH": f"{w}/bin:{os.environ['PATH']}", "W": str(w)})
        env.start()
        self.addCleanup(env.stop)
        self.said = []
        self.where = {"dev": "me@10.0.0.9", "take_sh": [f"{w}/gone/take.sh", f"{w}/bin/take.sh"],
                      "captures": f"{w}/dev", "bench": f"{w}/bench"}

    def put(self, name, text="x"):
        (self.w / name).write_text(text)

    def taking(self, **limits):
        return taking.Taking(self.said.append, self.w / "tray", self.where, {**taking.LIMITS, "again": 0, **limits})

    def calls(self):
        return (self.w / "calls").read_text().replace(str(self.w), "W").splitlines()

    def refused(self, words, **limits):
        began = time.monotonic()
        with self.assertRaises(taking.Refused) as no:
            self.taking(**limits).whole(*ROW)
        self.assertIn(words, str(no.exception))
        self.assertLess(time.monotonic() - began, 5, "said, not hung")
        self.assertEqual([p.name for p in (self.w / "bench/takes").iterdir()], [], "nothing half made is left")
        self.assertIn(words, " ".join((self.w / "tray/last.txt").read_text().split()))

    def test_the_phone_at_the_dev_box(self):
        self.put("phone-dev", "device")
        names, line = self.taking().whole(*ROW)
        self.assertEqual(names, ["Overhead for the Greataxe, 2 Jan 03:04"])
        self.assertEqual(line, "You stood about 36 degrees off (over 38 is refused); the tip was seen in 100% of the pictures, the butt in 93%.")
        self.assertEqual(self.said, ["Looking for the phone", "Making the take on the dev box (about a minute)", "Bringing the take here"])
        self.assertEqual(self.calls(), [
            "adb here devices", "ssh me@10.0.0.9", "adb dev devices", "ssh me@10.0.0.9",
            "take.sh RF1 import --blow overhead --weapon greataxe",
            "rsync me@10.0.0.9:W/dev/takes/overhead-20270102-030405/ W/bench/takes/.overhead-20270102-030405.part/",
        ])
        put = self.w / "bench/takes/overhead-20270102-030405"
        self.assertEqual(tomllib.loads((put / "take.toml").read_text())["name"], names[0])
        self.assertTrue((put / "frames/0001.jpg").is_file())

    def test_the_phone_at_his_pc(self):
        self.put("phone-here", "device")
        self.taking().whole(*ROW)
        self.assertEqual(self.said[1:3], ["Copying the clip from the phone", "Sending the clip to the dev box"])
        self.assertIn("take.sh RF1 import --blow overhead --weapon greataxe W/dev/clips/20270102_030405.mp4", self.calls())
        self.assertEqual(list((self.w / "tray/clips").iterdir()), [], "no clip stays on his PC")

    def test_the_same_clip_again_has_another_name(self):
        self.put("phone-dev", "device")
        (self.w / "bench/my-grips.toml").write_text('[blow.x]\nname = "Overhead for the Greataxe, 2 Jan 03:04, no. 2"\n')
        first, _ = self.taking().whole(*ROW)
        second, line = self.taking().whole(*ROW)
        self.assertEqual(second, [first[0] + ", no. 3"], "the second is a movement in his table")
        self.assertIn("the same clip as a take you had", line)
        self.assertEqual(len(list((self.w / "bench/takes").iterdir())), 2)

    def test_two_movements_in_a_clip_are_two_takes(self):
        self.put("phone-dev", "device")
        self.put("made", "overhead-20270102-030405 overhead-20270102-030405-2")
        names, _ = self.taking().whole(*ROW)
        self.assertEqual(names, ["Overhead for the Greataxe, 2 Jan 03:04", "Overhead for the Greataxe, 2 Jan 03:04, no. 2"])

    def test_what_stands_in_the_way_is_said(self):
        self.refused("No phone answers, neither on this PC nor on the dev box")
        self.put("phone-dev", "unauthorized")
        self.refused("say yes on its screen")
        self.put("phone-dev", "device")
        for words in ("Not imported. This clip has 30 pictures a second and a blow needs 100",
                      "Movement 1 (6.0 s) is no take: He stood about 48 degrees off",
                      "Not imported. He never stands still"):
            self.put("import-says", f"The phone's newest clip: x.mp4\n{words}\n")
            self.refused(words)
        (self.w / "import-says").unlink()
        self.put("rsync-cut")
        self.refused("The dev box (10.0.0.9) does not answer")
        self.where["take_sh"].pop()
        self.refused("The dev box has no take.sh")
        self.put("ssh-down")
        self.refused("The dev box (10.0.0.9) does not answer")
        self.where["bench"] += "/gone"
        self.refused("The pose bench is not at")

    def test_the_phone_at_his_pc_has_its_own_words(self):
        self.put("phone-here", "device")
        self.put("pull-fails")
        self.refused("The clip could not be copied from the phone")
        self.put("no-clip")
        self.refused("There is no video in the phone's camera folder")

    def test_a_step_that_hangs_ends(self):
        self.put("phone-dev", "device")
        self.put("import-hangs")
        self.refused("did not finish the take in time", **{"import": 1})
        self.put("ssh-hangs")
        self.refused("does not answer", look=0.5)

    def test_one_run_at_a_time(self):
        self.put("phone-dev", "device")
        self.put("import-slow")
        first = threading.Thread(target=lambda: self.taking().whole(*ROW))
        first.start()
        while not self.said:
            time.sleep(0.01)
        with self.assertRaisesRegex(taking.Refused, "being made already"):
            self.taking().whole(*ROW)
        first.join()
        self.assertEqual(sum(c.startswith("take.sh") for c in self.calls()), 1)
        # One whose caller was lost still runs there.
        with open(self.w / "dev/.tray-import.lock", "a") as lock:
            fcntl.flock(lock, fcntl.LOCK_EX)
            with self.assertRaisesRegex(taking.Refused, "still at the take before"):
                self.taking().whole(*ROW)

    def test_the_bench_is_opened_once(self):
        bench = self.w / "bench"
        with self.assertRaisesRegex(taking.Refused, "The pose bench is not at"):
            taking.open_bench(bench)
        (bench / "pose").write_text(f"#!/bin/sh\necho started >>{self.w}/opened\n")
        (bench / "pose").chmod(0o755)
        with open(bench / ".my-grips.toml.open", "a") as lock:
            fcntl.flock(lock, fcntl.LOCK_EX)
            self.assertIn("open already", taking.open_bench(bench))
        self.assertFalse((self.w / "opened").exists())
        self.assertIn("starting", taking.open_bench(bench))
        for _ in range(100):
            if (self.w / "opened").exists():
                break
            time.sleep(0.02)
        self.assertEqual((self.w / "opened").read_text(), "started\n")


if __name__ == "__main__":
    unittest.main()
