"""The tray's steps (tray/taking.py) with stand-ins for adb, ssh, rsync and the import: no phone, no
PC, no window; the menu is built on a stand-in for GTK that writes down what it is told. `take.sh
test` runs it; so does `python3 -m unittest` here (CONTENT and WORDS name the game's tables)."""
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
sys.path[:0] = [str(HERE.parent / "tray"), str(HERE.parent)]
import skills  # noqa: E402
import taking  # noqa: E402
import tray  # noqa: E402

CONTENT = Path(os.environ.get("CONTENT", "/content"))
WORDS = Path(os.environ.get("WORDS", "/words/en.toml"))
AXE = taking.Skill("greataxe", "greataxe", "Greataxe", "overhead")
KICK = taking.Skill("greataxe", "kick", "Kick", None, True)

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
what=$1
while [ $# -gt 0 ]; do case "$1" in --weapon) weapon=$2 ;; --skill) skill=$2 ;; esac; shift; done
if [ "$what" = keep ]; then
  echo "Film: $GM_CAPTURE_DIR/clips/${weapon}_$skill-20270102-030405.mp4"
  echo "No take was made: it is kept as film."
  exit 0
fi
for t in $(cat "$W/made"); do
  mkdir -p "$GM_CAPTURE_DIR/takes/$t/frames"; echo x >"$GM_CAPTURE_DIR/takes/$t/frames/0001.jpg"
  printf 'format = 1\\nname = "Overhead, filmed"\\nlike = "overhead"\\n' >"$GM_CAPTURE_DIR/takes/$t/take.toml"
  echo "Marks found: tip 100%, butt 93%. Haft filled in between in 16 frames."
  echo "View: side (guessed). He stood about 36 degrees off, by his pipe (over 38 is refused)."
  echo "Take: $GM_CAPTURE_DIR/takes/$t"
done
""",
}


def made_list():
    return skills.written(*skills.listed(CONTENT, WORDS))


def known():
    grips = tomllib.loads((CONTENT / "grips.toml").read_text())
    return set(grips["blow"]), set(grips["prop"])


class TheList(unittest.TestCase):
    """The menu's list as the game's tables have it."""

    @classmethod
    def setUpClass(cls):
        cls.weapons, cls.wrong = taking.skills(made_list(), known=known())
        cls.has = {w: {s.skill: s for s in its} for w, _, its in cls.weapons}

    def test_known_rows(self):
        self.assertEqual(self.wrong, [])
        for key, blow in {
            "greataxe greataxe": "overhead", "warhammer warhammer": "overhead", "greatsword greatsword": "overhead",
            "spear spear": "thrust", "staff staff": "sweep", "scythe scythe": "sweep", "warhammer slam": "slam",
            "sword pommel": "pommel", "greataxe kick": None, "greataxe parry": None, "spear dash": None,
            "sword sword_2": None, "staff firebolt": None,
        }.items():  # fmt: skip
            weapon, skill = key.split()
            self.assertEqual(self.has[weapon][skill].blow, blow, key)
        self.assertEqual(self.has["greataxe"]["parry"].name, "Parry")
        self.assertEqual(self.has["greataxe"]["parry"].key, "greataxe_parry")
        self.assertEqual(self.has["greataxe"]["overhead"].name, "Mighty Strike", "the player's word, not the key")

    def test_whose_each_skill_is(self):
        own = lambda w: [k for k, s in self.has[w].items() if not s.every]
        self.assertEqual(own("greataxe"), ["greataxe", "tiger_roar", "primal_rage"])
        self.assertEqual(own("sword"), ["sword", "sword_2", "sword_3", "thrust", "pommel", "illusion_slash", "break_armor"])
        self.assertEqual(own("pistol"), ["pistol"])
        every = [k for k, s in self.has["greataxe"].items() if s.every]
        self.assertEqual(every[:3], ["parry", "brace", "kick"])
        self.assertEqual(list(self.has["greataxe"])[-len(every):], every, "they stand last")
        for weapon in self.has:
            self.assertEqual([k for k, s in self.has[weapon].items() if s.every], every)
        # A shield's, a book's, a creature's, a gun build's hands and a retired one are nobody's here.
        there = {k for its in self.has.values() for k in its}
        self.assertFalse(there & {"shield_wall", "shield_bash", "mend", "drill", "quake", "fists", "knife_hands", "backstab"})

    def test_the_weapons_a_player_holds(self):
        order = list(self.has)
        self.assertEqual(order[0], "greatsword")
        self.assertLess(order.index("staff"), order.index("sword"), "two hands first")
        self.assertLess(order.index("wand"), order.index("bow"), "what shoots last")
        self.assertFalse(set(order) & {"maul", "practice_sword", "thorn_staff", "shield"})
        items = tomllib.loads((CONTENT / "items.toml").read_text())["template"]
        self.assertEqual(sorted(order), sorted(t["model"] for t in items if t["kind"] == "weapon"))


class HisLines(unittest.TestCase):
    MADE = "Axe (axe) | Axe (axe) | film\nMaul (maul) | Maul (maul) | slam\nevery weapon | Kick (kick) | film\n"
    KNOWN = ({"slam", "thrust"}, {"axe", "maul", "shield"})

    def has(self, own):
        weapons, wrong = taking.skills(self.MADE, own, self.KNOWN)
        return {s.key: s for _, _, its in weapons for s in its}, wrong

    def test_the_shipped_file_changes_nothing(self):
        text = (HERE.parent / "tray/my-skills.txt").read_text()
        self.assertEqual(self.has(text), self.has(""))
        # And each of its examples is a good line once the # is away.
        tried = "\n".join(x[2:] for x in text.splitlines() if x.count("|") == 2 and not x.startswith("#  "))
        good, wrong = taking._rows(tried, known())
        self.assertEqual((len(good), wrong), (3, []))

    def test_his_line_wins(self):
        has, wrong = self.has("axe | axe | slam\nmaul | kick | thrust\nevery weapon | kick | slam\n")
        self.assertEqual(wrong, [])
        self.assertEqual({k: s.blow for k, s in has.items()},
                         {"axe_axe": "slam", "axe_kick": "slam", "maul_maul": "slam", "maul_kick": "thrust"})
        self.assertEqual((has["maul_kick"].name, has["maul_kick"].every), ("Kick", True), "its name and place stay")

    def test_a_weapon_and_a_skill_of_his_own(self):
        has, _ = self.has("Shield (shield) | shield_bash | film\n")
        self.assertEqual((has["shield_shield_bash"].name, has["shield_shield_bash"].blow), ("Shield bash", None))
        self.assertIn("shield_kick", has)

    def test_wrong_lines_are_said_and_the_others_kept(self):
        has, wrong = self.has("# a word\n\naxe | axe | spin\nspoon | axe | slam\naxe | axe\naxe | $x | slam\n"
                              "axe | " + "f" * 40 + " | slam\naxe | axe | slam\n")
        self.assertEqual(has["axe_axe"].blow, "slam")
        for line, words in zip(wrong, ["Line 3: the game has no movement “spin”", "Line 4: the game has no weapon “spoon”",
                                       "Line 5: it needs three parts", "Line 6: a skill's word is", "Line 7: the weapon and"],
                               strict=True):
            self.assertIn(words, line)
        self.assertEqual(len(taking.skills("", "$x | a | slam")[1]), 1, "no table to ask: a shell's word is still none")


class Item:
    def __init__(self, words=None):
        self.words, self.can, self.under, self.does, self.more = words, True, None, None, ""

    new_with_label = classmethod(lambda cls, words: cls(words))

    def set_sensitive(self, can):
        self.can = can

    def set_submenu(self, menu):
        self.under = menu

    def set_tooltip_text(self, words):
        self.more = words

    def connect(self, _, does):
        self.does = does


class Menu(list):
    show_all = lambda self: None


class TheMenu(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.here = Path(self.tmp.name)
        (self.here / "skills.txt").write_text(made_list())
        at = mock.patch.object(tray, "HERE", self.here)
        at.start()
        self.addCleanup(at.stop)
        self.tray = tray.Tray.__new__(tray.Tray)
        self.tray.Gtk = mock.Mock(Menu=Menu, MenuItem=Item, SeparatorMenuItem=Item)
        self.tray.bench, self.tray.job, self.tray.step, self.tray.since = self.here, None, "Working", 0.0

    def words(self, menu):
        return [i.words or "-" for i in menu]

    def test_a_weapon_then_its_skill(self):
        menu = self.tray.made_menu()
        words = self.words(menu)
        self.assertEqual(words[:4], ["Open the pose bench", "-", "Greatsword", "Claymore"])
        self.assertEqual(words[-6:], ["-", "Change this list (my-skills.txt)", "What the last take said", "The takes folder", "-", "Quit"])
        under = menu[words.index("Greataxe")].under
        self.assertEqual(self.words(under)[:6], [
            "Greataxe (greataxe_greataxe)", "Tiger Roar (greataxe_tiger_roar): film only",
            "Primal Rage (greataxe_primal_rage): film only", "-", "Parry (greataxe_parry): film only",
            "Block (greataxe_brace): film only",
        ])  # fmt: skip
        self.assertIn("becomes the take greataxe_greataxe", under[0].more)
        self.assertIn("kept as the film greataxe_parry", under[4].more)
        for item in [*menu, *(i for m in menu if m.under is not None for i in m.under)]:
            self.assertTrue(item.can, f"grey: {item.words}")
            self.assertTrue(item.words is None or item.does or item.under, f"does nothing: {item.words}")
        with mock.patch.object(self.tray, "take") as take:
            under[4].does(None)
        self.assertEqual(take.call_args[0][0].key, "greataxe_parry")

    def test_while_a_take_is_made(self):
        self.tray.job = object()
        menu = self.tray.made_menu()
        grey = [i.words for i in menu if not i.can]
        self.assertIn("A take is being made: Working", grey[0])
        self.assertEqual(grey[2], "Greatsword")
        self.assertTrue(all(i.under is None for i in menu))
        self.assertTrue(menu[0].can and menu[-1].can, "the bench and Quit stay")

    def test_a_wrong_line_can_be_pressed(self):
        (self.here / "my-skills.txt").write_text("greataxe | greataxe | spin | x\n")
        wrong = [i for i in self.tray.made_menu() if (i.words or "").startswith("Not understood")]
        self.assertEqual([i.words for i in wrong], ["Not understood: Line 1: it needs three parts with | between them"])
        self.assertTrue(wrong[0].can and wrong[0].does)

    def test_no_list(self):
        (self.here / "skills.txt").unlink()
        self.assertTrue(any("run take.sh tray-install" in w for w in self.words(self.tray.made_menu())))


class Names(unittest.TestCase):
    def test_a_name_he_has_gets_a_number(self):
        name = lambda taken: taking.a_new_name("maul_kick", "maul_kick-20261228-182021b", taken)
        self.assertEqual(name(set()), "maul_kick, 28 Dec 18:20")
        self.assertEqual(name({"maul_kick, 28 dec 18:20"}), "maul_kick, 28 Dec 18:20, no. 2")
        self.assertEqual(name({"maul_kick, 28 dec 18:20", "maul_kick, 28 dec 18:20, no. 2"}), "maul_kick, 28 Dec 18:20, no. 3")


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
        self.put("made", "greataxe_greataxe-20270102-030405")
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
            self.taking(**limits).whole(AXE)
        self.assertIn(words, str(no.exception))
        self.assertLess(time.monotonic() - began, 5, "said, not hung")
        self.assertEqual([p.name for p in (self.w / "bench/takes").iterdir()], [], "nothing half made is left")
        self.assertIn(words, " ".join((self.w / "tray/last.txt").read_text().split()))

    def test_the_phone_at_the_dev_box(self):
        self.put("phone-dev", "device")
        names, line, _ = self.taking().whole(AXE)
        self.assertEqual(names, ["greataxe_greataxe, 2 Jan 03:04"])
        self.assertEqual(line, "You stood about 36 degrees off (over 38 is refused); the tip was seen in 100% of the pictures, the butt in 93%.")
        self.assertEqual(self.said, ["Looking for the phone", "Making the take on the dev box (about a minute)", "Bringing the take here"])
        self.assertEqual(self.calls(), [
            "adb here devices", "ssh me@10.0.0.9", "adb dev devices", "ssh me@10.0.0.9",
            "take.sh RF1 import --blow overhead --weapon greataxe --skill greataxe",
            "rsync me@10.0.0.9:W/dev/takes/greataxe_greataxe-20270102-030405/ W/bench/takes/.greataxe_greataxe-20270102-030405.part/",
        ])
        put = self.w / "bench/takes/greataxe_greataxe-20270102-030405"
        self.assertEqual(tomllib.loads((put / "take.toml").read_text())["name"], names[0])
        self.assertTrue((put / "frames/0001.jpg").is_file())

    def test_the_phone_at_his_pc(self):
        self.put("phone-here", "device")
        self.taking().whole(AXE)
        self.assertEqual(self.said[1:3], ["Copying the clip from the phone", "Sending the clip to the dev box"])
        self.assertIn("take.sh RF1 import --blow overhead --weapon greataxe --skill greataxe W/dev/clips/20270102_030405.mp4", self.calls())
        self.assertEqual(list((self.w / "tray/clips").iterdir()), [], "no clip stays on his PC")

    def test_the_same_clip_again_has_another_name(self):
        self.put("phone-dev", "device")
        (self.w / "bench/my-grips.toml").write_text('[blow.x]\nname = "greataxe_greataxe, 2 Jan 03:04, no. 2"\n')
        first, _, _ = self.taking().whole(AXE)
        second, line, _ = self.taking().whole(AXE)
        self.assertEqual(second, [first[0] + ", no. 3"], "the second is a movement in his table")
        self.assertIn("the same clip as a take you had", line)
        self.assertEqual(len(list((self.w / "bench/takes").iterdir())), 2)

    def test_a_skill_without_a_path_is_kept_as_film(self):
        self.put("phone-dev", "device")
        made = self.taking().whole(KICK)
        self.assertEqual(made, (["greataxe_kick, 2 Jan 03:04"], "No take was made: it is kept as film.", True))
        self.assertEqual(self.calls()[-1], "take.sh RF1 keep --weapon greataxe --skill kick")
        self.assertEqual(list((self.w / "bench/takes").iterdir()), [])
        with mock.patch.object(tray, "notice") as notice:
            tray.tell_done(made)
        self.assertEqual(notice.call_args[0], ("Kept as film: greataxe_kick, 2 Jan 03:04", made.line))

    def test_a_clip_on_the_dev_box_needs_no_phone(self):
        self.taking().whole(AXE, "/there/x.mp4")
        self.assertFalse([c for c in self.calls() if "adb here" in c])
        self.assertIn("take.sh  import --blow overhead --weapon greataxe --skill greataxe /there/x.mp4", self.calls())

    def test_two_movements_in_a_clip_are_two_takes(self):
        self.put("phone-dev", "device")
        self.put("made", "greataxe_greataxe-20270102-030405 greataxe_greataxe-20270102-030405-2")
        names, _, _ = self.taking().whole(AXE)
        self.assertEqual(names, ["greataxe_greataxe, 2 Jan 03:04", "greataxe_greataxe, 2 Jan 03:04, no. 2"])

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
        first = threading.Thread(target=lambda: self.taking().whole(AXE))
        first.start()
        while not self.said:
            time.sleep(0.01)
        with self.assertRaisesRegex(taking.Refused, "being made already"):
            self.taking().whole(AXE)
        first.join()
        self.assertEqual(sum(c.startswith("take.sh") for c in self.calls()), 1)
        # One whose caller was lost still runs there.
        with open(self.w / "dev/.tray-import.lock", "a") as lock:
            fcntl.flock(lock, fcntl.LOCK_EX)
            with self.assertRaisesRegex(taking.Refused, "still at the take before"):
                self.taking().whole(AXE)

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
