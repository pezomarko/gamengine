"""What the tray's menu does, without a window: from the phone's newest clip to a take in the
bench's `takes/`. Each step has a time limit and says its failure in plain words.

It runs on his PC with Python alone. The clip is read, followed and fitted on the dev box, by
`take.sh import` over ssh (his PC has four old cores); where that is, stands in `where.json`,
which `take.sh tray-install` writes.
"""

import fcntl
import json
import os
import re
import shlex
import signal
import subprocess
import threading
import time
import tomllib
from pathlib import Path
from typing import NamedTuple

HERE = Path(__file__).resolve().parent
CAMERA = "/sdcard/DCIM/Camera"
PLAIN = re.compile(r"[A-Za-z0-9_.-]+")
SSH = ["ssh", "-o", "BatchMode=yes", "-o", "ConnectTimeout=6", "-o", "ServerAliveInterval=5", "-o", "ServerAliveCountMax=3"]
BUSY = 75
# Seconds a step may take. (An import takes about 45; the first one after a change of its image
# also builds that, a minute or two.)
LIMITS = {"look": 20, "ask": 15, "pull": 180, "send": 180, "import": 300, "bring": 120}


class Refused(Exception):
    """No take, and why, in the words he reads."""


class Done(NamedTuple):
    names: list  # of the takes, or of the one film
    line: str  # what matters of it, in a sentence
    film: bool = False  # kept as film: there is no take of it


# The menu's list


EVERY = "every weapon"
FILM = "film"
KEY = re.compile(r"[a-z0-9_]+")


class Skill(NamedTuple):
    weapon: str
    skill: str
    name: str  # as the game shows it
    blow: str | None  # the [blow.NAME] it is laid over; None: kept as film
    every: bool = False  # what a player has with any weapon

    @property
    def key(self):
        return f"{self.weapon}_{self.skill}"


def _known(bench):
    """The game's movements and weapons, from the bench's own table; None where there is none."""
    for table in ("bundle/assets/content/grips.toml", "my-grips.toml"):
        try:
            grips = tomllib.loads((Path(bench) / table).read_text())
            return set(grips["blow"]), set(grips["prop"])
        except (OSError, KeyError, tomllib.TOMLDecodeError):
            continue
    return None


def _named(cell):
    """`Mighty Strike (overhead)` or `overhead` -> its key, its name (None: not said)."""
    found = re.fullmatch(r"(.+?) ?\((.*)\)", cell)
    return (found[2].strip(), found[1]) if found else (cell, None)


def _rows(text, known):
    """The lines of a list -> [(weapon, its name, skill, its name, movement)], [what is wrong]."""
    good, wrong = [], []
    for n, line in enumerate(text.splitlines(), 1):
        if not line.strip() or line.strip().startswith("#"):
            continue
        cells = [" ".join(c.split()) for c in line.split("|")]
        if len(cells) != 3 or not all(cells):
            wrong.append(f"Line {n}: it needs three parts with | between them")
            continue
        (weapon, called), (skill, name), blow = _named(cells[0]), _named(cells[1]), cells[2]
        if weapon != EVERY and (not KEY.fullmatch(weapon) or (known and weapon not in known[1])):
            wrong.append(f"Line {n}: the game has no weapon “{weapon}”")
        elif not KEY.fullmatch(skill):
            wrong.append(f"Line {n}: a skill's word is small letters, digits and _, not “{skill}”")
        elif len(weapon) + len(skill) > 40:
            wrong.append(f"Line {n}: the weapon and the skill are longer than 40 letters together")
        elif blow != FILM and (not KEY.fullmatch(blow) or (known and blow not in known[0])):
            wrong.append(f"Line {n}: the game has no movement “{blow}” (or write: {FILM})")
        else:
            good.append((weapon, called, skill, name, None if blow == FILM else blow))
    return good, wrong


def _plain(key):
    return key.replace("_", " ").capitalize()


def skills(made, own="", known=None):
    """The made list, and his own lines over it -> [(weapon, its name, [Skill])], what is wrong with
    his lines. Of two lines for one skill the later wins, and one that names the weapon wins over
    `every weapon`."""
    ours, broken = _rows(made, known)
    his, wrong = _rows(own, known)
    called, skill_names, has = {}, {}, {}
    for weapon, name, skill, says, _ in ours + his:
        if weapon != EVERY:
            has.setdefault(weapon, {})
            called[weapon] = name or called.get(weapon) or _plain(weapon)
        skill_names[skill] = says or skill_names.get(skill) or _plain(skill)
    for lines in (ours, his):
        for weapon, _, skill, _, blow in sorted(lines, key=lambda r: r[0] != EVERY):
            for w in has if weapon == EVERY else [weapon]:
                old = has[w].get(skill)
                every = old.every if old else weapon == EVERY
                has[w][skill] = Skill(w, skill, skill_names[skill], blow, every)
    out = [(w, called[w], sorted(its.values(), key=lambda s: s.every)) for w, its in has.items()]
    return out, [f"skills.txt, {x[0].lower() + x[1:]}" for x in broken] + wrong


# Names


def _spelled(name):
    """As the bench compares names (own.rs `spelled`), and small and large letters as one."""
    return " ".join(name.split()).casefold()


def names_there(bench):
    """Every name he has: of the takes, and of the movements in any of his tables. (The bench
    opens a take under a movement's old name as that movement.)"""
    names = set()
    for file in Path(bench).glob("takes/*/take.toml"):
        found = re.search(r'^name = "(.*)"', file.read_text(errors="replace"), re.M)
        if found:
            names.add(_spelled(found[1]))
    for file in Path(bench).glob("*grips*.toml"):
        try:
            rows = tomllib.loads(file.read_text()).get("blow", {})
        except (OSError, tomllib.TOMLDecodeError):
            continue
        names |= {_spelled(row["name"]) for row in rows.values() if row.get("name")}
    return names


def a_new_name(label, folder, taken):
    """greataxe_parry, 28 Dec 18:20; with a number behind it where he has that name."""
    when = re.search(r"-(\d{8})-(\d{4})\d\d", folder)
    name = label
    if when:
        day = time.strptime(when[1], "%Y%m%d")
        month = "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec".split()[day.tm_mon - 1]
        name = f"{label}, {day.tm_mday} {month} {when[2][:2]}:{when[2][2:]}"
    out, n = name, 1
    while _spelled(out) in taken:
        n += 1
        out = f"{name}, no. {n}"
    return out


# Is the bench open?


def _held(file):
    """Whether somebody holds this lock. (The launcher holds one a table while its bench is open.)"""
    try:
        with open(file) as f:
            fcntl.flock(f, fcntl.LOCK_SH | fcntl.LOCK_NB)
            return False
    except BlockingIOError:
        return True
    except OSError:
        return False


def bench_open(bench):
    return any(_held(f) for f in Path(bench).glob(".*.toml.open"))


def open_bench(bench):
    """Starts it, apart from the tray. Its launcher says on the screen what goes wrong."""
    if bench_open(bench):
        return "The pose bench is open already: go on in its window."
    if not os.access(f"{bench}/pose", os.X_OK):
        raise Refused(f"The pose bench is not at {bench}.")
    none = subprocess.DEVNULL
    subprocess.Popen([f"{bench}/pose"], stdin=none, stdout=none, stderr=none, start_new_session=True)
    return "The pose bench is starting."


# One take


class Taking:
    """One whole run. `says(step)` hears each step as it begins."""

    def __init__(self, says=lambda step: None, here=HERE, where=None, limits=LIMITS):
        self.says, self.here, self.limits = says, Path(here), limits
        self.where = where or json.loads((self.here / "where.json").read_text())
        self.bench = Path(os.path.expanduser(self.where["bench"]))
        self.dev = self.where["dev"]
        self.child = None
        self.stopped = False

    def stop(self):
        self.stopped = True
        self._kill()

    def _kill(self):
        if self.child and self.child.poll() is None:
            try:
                os.killpg(self.child.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass

    def run(self, step, args, late, heard=None):
        """A program's exit code and what it said; `late` is said when its time is up."""
        if self.stopped:
            raise Refused("Stopped.")
        over = threading.Event()
        try:
            self.child = subprocess.Popen(
                args, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                text=True, errors="replace", start_new_session=True,
            )
        except OSError as e:
            raise Refused(f"{args[0]} could not be started here ({e.strerror}).") from e
        clock = threading.Timer(self.limits[step], lambda: (over.set(), self._kill()))
        clock.start()
        lines = []
        try:
            for line in self.child.stdout:
                lines.append(line.rstrip("\r\n"))
                if heard:
                    heard(lines[-1])
            code = self.child.wait()
        finally:
            clock.cancel()
            self.child.stdout.close()
        if self.stopped:
            raise Refused("Stopped.")
        if over.is_set():
            raise Refused(late)
        return code, lines

    def _dev_run(self, step, command, late, heard=None):
        code, lines = self.run(step, [*SSH, self.dev, command], late, heard)
        if code == 255:
            raise Refused(self._no_dev())
        return code, lines

    def _no_dev(self):
        return f"The dev box ({self.dev.split('@')[-1]}) does not answer. Is it on, and is this PC on the network?"

    # The phone: here, or at the dev box

    @staticmethod
    def _phones(lines):
        """What `adb devices` said -> the first phone that answers, whether one waits for his yes."""
        rows = [line.split("\t") for line in lines if "\t" in line]
        ready = [r[0] for r in rows if r[1].strip() == "device" and re.fullmatch(r"[A-Za-z0-9_.:-]+", r[0])]
        return (ready[0] if ready else None), any(r[1].strip() == "unauthorized" for r in rows)

    def _asked(self, ask):
        """`adb devices`; once more where that has just started adb, which may not see it yet."""
        lines = ask()
        phone, waits = self._phones(lines)
        if not phone and not waits and any("daemon started" in line for line in lines):
            time.sleep(self.limits.get("again", 2))
            lines = ask()
            phone, waits = self._phones(lines)
        return phone, waits, lines

    def find(self, clip=None):
        """-> the phone's serial, whether it is on this PC, and the dev box's take.sh. With a clip
        that is there already: no phone ("")."""
        self.says("Looking for the clip" if clip else "Looking for the phone")

        def here():
            try:
                return self.run("ask", ["adb", "devices"], "adb does not answer on this PC.")[1]
            except Refused:
                if self.stopped:
                    raise
                return []  # no adb here, or it hangs: the phone may still be at the dev box

        def there():
            trees = " ".join(shlex.quote(t) for t in self.where["take_sh"])
            look = f'for t in {trees}; do [ -x "$t" ] && echo "take.sh=$t" && break; done; adb devices'
            return self._dev_run("look", look, self._no_dev())[1]

        mine, waits, _ = (None, False, []) if clip else self._asked(here)
        theirs, waits_there, lines = self._asked(there)
        tool = next((line[8:] for line in lines if line.startswith("take.sh=")), None)
        if not tool:
            raise Refused("The dev box has no take.sh where this tray looks for it: run take.sh tray-install there again.")
        if clip:
            return "", False, tool
        if mine or theirs:
            return mine or theirs, bool(mine), tool
        if waits or waits_there:
            raise Refused("The phone asks whether this computer may read it: say yes on its screen, then press again.")
        raise Refused(
            "No phone answers, neither on this PC nor on the dev box. Is the cable in, "
            "the phone unlocked, USB debugging on?"
        )

    def fetch(self, phone):
        """The newest clip of a phone on this PC, brought to the dev box -> its path there."""
        self.says("Copying the clip from the phone")
        gone = "The phone stopped answering. Is the cable in?"
        adb = ["adb", "-s", phone]
        code, lines = self.run("ask", [*adb, "shell", f"ls -t {CAMERA}/*.mp4 2>/dev/null"], gone)
        clips = [line.strip() for line in lines if line.startswith(CAMERA)]
        if not clips:
            raise Refused(gone if any("error:" in x for x in lines) else "There is no video in the phone's camera folder.")
        name = clips[0].rsplit("/", 1)[-1]
        if not PLAIN.fullmatch(name):
            raise Refused(f"A clip's name I do not read: {name}")
        folder = self.here / "clips"
        folder.mkdir(exist_ok=True)
        mine = folder / name
        try:
            code, _ = self.run("pull", [*adb, "pull", clips[0], str(mine)], "The clip did not come from the phone in time.")
            if code:
                raise Refused("The clip could not be copied from the phone.")
            self.says("Sending the clip to the dev box")
            there = f"{self.where['captures']}/clips/"
            self._rsync("send", str(mine), f"{self.dev}:{there}", "The clip did not reach the dev box in time.")
        finally:
            mine.unlink(missing_ok=True)
        return there + name

    def _rsync(self, step, a, b, late):
        code, lines = self.run(step, ["rsync", "-a", "--timeout=15", "-e", shlex.join(SSH), a, b], late)
        if code:
            said = lines[-1] if lines else f"rsync ended with {code}"
            raise Refused(self._no_dev() if code in (10, 12, 30, 35, 255) else f"The copy failed: {said}")

    # The import, on the dev box

    def _tool(self, phone, tool, *words):
        """take.sh on the dev box, one at a time -> what its lines `Take: ` or `Film: ` name there."""
        # (The limit is kept there too: an import whose caller is gone ends by itself.)
        words = [tool, *words]
        command = (
            f"ANDROID_SERIAL={shlex.quote(phone)} GM_CAPTURE_DIR={shlex.quote(self.where['captures'])} "
            f"flock -n -E {BUSY} {shlex.quote(self.where['captures'] + '/.tray-import.lock')} "
            f"timeout -k 5 {self.limits['import']} {shlex.join(words)}"
        )
        code, lines = self._dev_run("import", command, "The dev box did not finish the take in time.")
        self.report = lines
        if code == BUSY:
            raise Refused("The dev box is still at the take before this one: press again in a minute.")
        if code in (124, 137):
            raise Refused("The dev box did not finish the take in time.")
        made = [line[6:].strip() for line in lines if line.startswith(("Take: ", "Film: "))]
        if code or not made:
            why = [x for x in lines if x.startswith("Not imported") or " is no take: " in x]
            raise Refused(" ".join(why) or (lines[-1] if lines else f"The import ended with {code} and said nothing."))
        return made

    def imported(self, phone, tool, clip, skill):
        """-> the takes' folders there."""
        self.says("Making the take on the dev box (about a minute)")
        words = ["--blow", skill.blow, "--weapon", skill.weapon, "--skill", skill.skill]
        return self._tool(phone, tool, "import", *words, *([clip] if clip else []))

    def kept(self, phone, tool, clip, skill):
        """A skill no take can be made of: the clip kept under its name -> the film's file there."""
        self.says("Keeping the film on the dev box")
        words = ["--weapon", skill.weapon, "--skill", skill.skill]
        return self._tool(phone, tool, "keep", *words, *([clip] if clip else []))[0]

    # The take, beside the bench

    def bring(self, there, label, taken):
        """A take's folder copied into the bench's `takes/` under a name he has not -> the name."""
        folder = there.rsplit("/", 1)[-1]
        if not PLAIN.fullmatch(folder) or folder.startswith("."):
            raise Refused(f"A take's name I do not read: {folder}")
        takes = self.bench / "takes"
        takes.mkdir(exist_ok=True)
        put = next(p for p in (takes / (folder + x) for x in ["", *(f"-again{n}" for n in range(2, 999))]) if not p.exists())
        # (The bench does not look at a folder whose name begins with a point.)
        part = takes / f".{put.name}.part"
        try:
            self._rsync("bring", f"{self.dev}:{there}/", f"{part}/", "The take did not come from the dev box in time.")
            name = a_new_name(label, folder, taken)
            toml = part / "take.toml"
            line = f"name = {json.dumps(name, ensure_ascii=False)}"
            text, n = re.subn(r"^name = .*$", lambda _: line, toml.read_text(), count=1, flags=re.M)
            if not n:
                raise Refused(f"The take {folder} came without a name.")
            toml.write_text(text)
            part.rename(put)
        except (Refused, OSError) as e:
            _put_away(part)
            if isinstance(e, OSError):
                raise Refused(f"The take could not be put beside the bench ({e}).") from e
            raise
        taken.add(_spelled(name))
        return name

    def whole(self, skill, clip=None):
        """The whole of it -> `Done`. `clip`: one on the dev box, and no phone is asked. Raises
        Refused."""
        self.report, self.began = [], time.time()
        with open(self.here / "run.lock", "a") as lock:
            try:
                fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except BlockingIOError:
                raise Refused("A take is being made already: wait for its notice.") from None
            why = None
            try:
                return self._steps(skill, clip)
            except Refused as e:
                why = str(e)
                raise
            finally:
                self._keep_report(skill.key, why)

    def _steps(self, skill, clip):
        if not self.bench.is_dir():
            raise Refused(f"The pose bench is not at {self.bench}.")
        phone, here, tool = self.find(clip)
        if here:
            clip = self.fetch(phone)
        if not skill.blow:
            film = self.kept(phone, tool, clip, skill)
            line = next((x for x in self.report if x.startswith("No take was made")), "")
            return Done([a_new_name(skill.key, film.rsplit("/", 1)[-1], set())], line, True)
        made = self.imported(phone, tool, clip, skill)
        self.says("Bringing the take here")
        taken = names_there(self.bench)
        shot = re.search(r"-\d{8}-\d{6}", made[0].rsplit("/", 1)[-1])
        again = bool(shot) and any(shot[0] in p.name for p in (self.bench / "takes").glob("[!.]*"))
        names = [self.bring(t, skill.key, taken) for t in made]
        line = what_matters(self.report)
        if again:
            line = f"It is the same clip as a take you had already. {line}"
        return Done(names, line)

    def _keep_report(self, label, why):
        """What the menu's *What the last take said* shows."""
        when = time.strftime("%d.%m.%Y. %H:%M", time.localtime(self.began))
        head = f"{label}, {when}, {time.time() - self.began:.0f} seconds"
        end = ["", why] if why and why not in self.report else []
        (self.here / "last.txt").write_text("\n".join([head, "", *self.report, *end]) + "\n")


def what_matters(report):
    """The one line of an import's report for the notice."""
    lost = [x for x in report if " is no take: " in x]
    if lost:
        return " ".join(lost)
    whole = "\n".join(report)
    off = re.search(r"stood about (\d+) degrees off.*?(\(over \d+ is refused\))?\.?$", whole, re.M)
    marks = re.search(r"tip (\d+)%, butt (\d+)%", whole)
    notes = [x[6:].rstrip(".") for x in report if x.startswith("Note: ")]
    said = [f"You stood about {off[1]} degrees off {off[2] or ''}".rstrip()] if off else []
    if notes:
        said += notes[:1]
    elif marks:
        said += [f"the tip was seen in {marks[1]}% of the pictures, the butt in {marks[2]}%"]
    return "; ".join(said) + "." if said else ""


def _put_away(part):
    """A half copied take's own files, and its two folders."""
    for folder in (part / "frames", part):
        if folder.is_dir():
            for f in folder.iterdir():
                if f.is_file():
                    f.unlink()
            try:
                folder.rmdir()
            except OSError:
                pass
